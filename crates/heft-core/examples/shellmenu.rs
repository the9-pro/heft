//! Pop the native shell context menu for a path at the mouse cursor:
//! `cargo run -p heft-core --example shellmenu -- C:\Windows\notepad.exe`.
//! HEFT_MENU_CLOSE_MS=n closes the menu by itself after n ms (smoke runs).

#[cfg(windows)]
fn main() {
    use heft_core::platform::{MenuItem, shell_context_menu};
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(point: *mut [i32; 2]) -> i32;
        fn EnumWindows(callback: unsafe extern "system" fn(*mut c_void, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn PostMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    unsafe extern "system" fn cancel(hwnd: *mut c_void, pid: isize) -> i32 {
        // WM_CANCELMODE ends the menu loop of the owner window (the hidden
        // window of the menu thread, so every window of this process gets it).
        let mut owner = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut owner);
            if owner as isize == pid {
                PostMessageW(hwnd, 0x1F, 0, 0);
            }
        }
        1
    }

    let path = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut at = [0i32; 2];
    unsafe { GetCursorPos(&mut at) };
    if let Some(ms) = std::env::var("HEFT_MENU_CLOSE_MS").ok().and_then(|s| s.parse::<u64>().ok()) {
        let pid = unsafe { GetCurrentProcessId() };
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            unsafe { EnumWindows(cancel, pid as isize) };
        });
    }
    let extra = [
        MenuItem { id: 1, label: "Heft: rescan".into(), separator_before: false, enabled: true },
        MenuItem { id: 2, label: "Heft: disabled item".into(), separator_before: true, enabled: false },
    ];
    let result = shell_context_menu(std::path::Path::new(&path), 0, at[0], at[1], &extra);
    println!("{result:?}");
}

#[cfg(not(windows))]
fn main() {
    println!("the shell context menu exists on Windows only");
}
