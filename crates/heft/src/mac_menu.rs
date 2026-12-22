//! The menu bar on macOS. Without one AppKit has no Quit, Hide or Minimize at all, not even
//! their keys. The menu takes its key equivalents from the keymap, so the keys are bound first.

use crate::app::HeftApp;
use crate::i18n::t;
use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use gpui_kit::*;

actions!(heft_mac, [About, Hide, HideOthers, ShowAll, Quit, Minimize, CloseWindow]);

/// Once, when the window is open.
pub fn init(app: WeakEntity<HeftApp>, cx: &mut App) {
    // No key context: they work wherever the focus is.
    cx.bind_keys([
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
    ]);
    let closing = app.clone();
    cx.on_action(move |_: &About, cx| {
        let _ = app.update(cx, |app, cx| {
            if !app.upd.open {
                app.toggle_about(cx);
            }
        });
    });
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, cx| with_window(cx, |window, _| window.minimize_window()));
    // Both close the window, as its button does: that waits for removals, saves what is still being
    // written and then quits (main.rs).
    let close = move |cx: &mut App| {
        let app = closing.clone();
        with_window(cx, move |window, cx| {
            if app.update(cx, |app, _| app.may_close()).unwrap_or(true) {
                window.remove_window();
            }
        });
    };
    let quit = close.clone();
    cx.on_action(move |_: &CloseWindow, cx| close(cx));
    cx.on_action(move |_: &Quit, cx| quit(cx));
    set(cx);
}

/// (Re)build the menu in the current language.
pub fn set(cx: &App) {
    cx.set_menus([
        Menu::new("Heft").items([
            MenuItem::action(t("mac-menu-about"), About),
            MenuItem::separator(),
            MenuItem::action(t("mac-menu-hide"), Hide),
            MenuItem::action(t("mac-menu-hide-others"), HideOthers),
            MenuItem::action(t("mac-menu-show-all"), ShowAll),
            MenuItem::separator(),
            MenuItem::action(t("mac-menu-quit"), Quit),
        ]),
        // The text fields' own actions, so the fields and the tree keep their keys.
        Menu::new(t("mac-menu-edit")).items([
            MenuItem::os_action(t("mac-menu-undo"), Undo, OsAction::Undo),
            MenuItem::os_action(t("mac-menu-redo"), Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action(t("mac-menu-cut"), Cut, OsAction::Cut),
            MenuItem::os_action(t("mac-menu-copy"), Copy, OsAction::Copy),
            MenuItem::os_action(t("mac-menu-paste"), Paste, OsAction::Paste),
            MenuItem::os_action(t("mac-menu-select-all"), SelectAll, OsAction::SelectAll),
        ]),
        Menu::new(t("mac-menu-window")).items([
            MenuItem::action(t("mac-menu-minimize"), Minimize),
            MenuItem::action(t("mac-menu-close"), CloseWindow),
        ]),
    ]);
}

/// Deferred: an action from a key arrives while its window is being updated.
fn with_window(cx: &mut App, f: impl FnOnce(&mut Window, &mut App) + 'static) {
    cx.defer(move |cx| {
        if let Some(window) = cx.windows().first() {
            let _ = window.update(cx, |_, window, cx| f(window, cx));
        }
    });
}
