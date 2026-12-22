#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Log lines go to stderr. `std`'s macro panics when the program that started this one has closed
/// that pipe; a lost log line must not end the app.
macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod actions;
mod ai;
mod ai_card;
mod ai_chat;
mod ai_chat_backend;
mod ai_chat_compose;
mod ai_chat_error;
mod ai_chat_rows;
mod ai_chat_sheets;
mod ai_confirm;
mod ai_demo;
mod ai_dev;
mod ai_host;
mod ai_labels;
mod ai_panel;
mod ai_tip;
mod app;
mod autopilot;
mod crash;
mod crash_mark;
mod filetype;
mod fit;
mod i18n;
mod jobs;
#[cfg(target_os = "macos")]
mod mac_menu;
mod mcp_ui;
mod menu;
mod missing;
mod nav;
mod panels;
mod parts;
mod perf;
mod proxy;
mod removal;
mod rows;
mod settings_file;
mod snapshot;
mod snapshot_swap;
mod snapshot_ui;
mod start;
mod state;
mod statusbar;
mod table;
mod theme;
mod titlebar;
mod tm_anim;
mod tm_annotate;
mod tm_layout;
mod tm_raster;
mod toolbar;
mod treemap;
mod update;
mod update_install;
mod update_ui;
mod version;
mod window_state;

use gpui_kit::component::TitleBar;
use gpui_kit::*;
use std::path::PathBuf;

fn main() {
    version::init();
    snapshot::since_start();
    // Started as the elevated helper: serve the pipe and exit, no window.
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if let Some(code) = heft_core::elevate::helper_main(&args) {
        std::process::exit(code);
    }
    heft_core::platform::no_drive_prompts();
    // No console in the release build: every panic goes to <data>\crash.log (crash.rs).
    crash::install();
    // `heft mcp`: the MCP server for the person's own agents, on stdin/stdout, no window.
    if args.get(1).is_some_and(|a| a == "mcp") {
        std::process::exit(heft_ai::mcp::serve());
    }
    crash::window_mode();
    perf::init();
    let start = args.get(1).map(PathBuf::from);
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        crash::ui_started();
        gpui_kit::init(cx);
        actions::bind_keys(cx);
        let settings = state::Settings::load();
        heft_i18n::init(&settings.lang);
        i18n::component_locale();
        // HEFT_NO_ACTIVATE: test runs open the window without taking focus from the person at the machine.
        let activate = std::env::var_os("HEFT_NO_ACTIVATE").is_none();
        let (display_id, window_bounds) = window_state::restore(&settings, cx);
        let options = WindowOptions {
            window_bounds: Some(window_bounds),
            display_id,
            window_min_size: Some(size(px(900.), px(520.))),
            focus: activate,
            ..TitleBar::window_options()
        };
        let res = gpui_kit::open_window(options, cx, |window, cx| {
            // Follow the system appearance; HEFT_THEME=light|dark overrides it.
            theme::sync(window, cx);
            let view = cx.new(|cx| app::HeftApp::new(start.clone(), window, cx));
            let focus = view.read(cx).focus.clone();
            focus.focus(window, cx);
            view
        });
        let (handle, _view) = res.unwrap_or_else(|e| crash::cannot_start(&format!("{e:#}")));
        #[cfg(target_os = "macos")]
        mac_menu::init(_view.downgrade(), cx);
        if activate {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
        }
        cx.set_quit_mode(QuitMode::Explicit);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                // A snapshot or findings still being written would be lost.
                snapshot::flush();
                quit_when_idle(cx);
            }
        })
        .detach();
        if activate {
            cx.activate(true);
        }
    });
}

/// Explorer's delete or paste, started from the row menu, works inside this
/// process (its progress window stays): quitting now would cut it off halfway.
fn quit_when_idle(cx: &mut App) {
    use heft_core::platform::shell_busy;
    if !shell_busy() {
        return cx.quit();
    }
    cx.spawn(async move |cx: &mut AsyncApp| {
        while shell_busy() {
            cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}
