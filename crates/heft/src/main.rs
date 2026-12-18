#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod ai;
mod ai_card;
mod ai_chat;
mod ai_chat_backend;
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
mod filetype;
mod i18n;
mod jobs;
mod mcp_ui;
mod menu;
mod nav;
mod panels;
mod parts;
mod perf;
mod rows;
mod snapshot;
mod snapshot_swap;
mod snapshot_ui;
mod start;
mod state;
mod statusbar;
mod table;
mod theme;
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
    // No console in the release build: keep the last panic where it can be found.
    std::panic::set_hook(Box::new(|info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let _ = std::fs::write(std::env::temp_dir().join("heft-crash.log"), format!("{info}
{bt}"));
        eprintln!("{info}");
    }));
    // `heft mcp`: the MCP server for the person's own agents, on stdin/stdout, no window.
    if args.get(1).is_some_and(|a| a == "mcp") {
        std::process::exit(heft_ai::mcp::serve());
    }
    perf::init();
    let start = args.get(1).map(PathBuf::from);
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        actions::bind_keys(cx);
        let settings = state::Settings::load();
        heft_i18n::init(&settings.lang);
        i18n::component_locale();
        let (w, h) = settings.window;
        // HEFT_NO_ACTIVATE: test runs open the window without taking focus from the person at the machine.
        let activate = std::env::var_os("HEFT_NO_ACTIVATE").is_none();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(w), px(h)), cx))),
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
        if let Ok((handle, _)) = res {
            if activate {
                let _ = handle.update(cx, |_, window, _| window.activate_window());
            }
        }
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                // A snapshot or findings still being written would be lost.
                snapshot::flush();
                cx.quit();
            }
        })
        .detach();
        if activate {
            cx.activate(true);
        }
    });
}
