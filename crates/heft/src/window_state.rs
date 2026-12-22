//! The window's size, whether it is maximized and its display, kept between runs.

use crate::app::HeftApp;
use crate::state::Settings;
use gpui_kit::*;

/// Where to open the window: centred on the display it was on, on the main one when that is gone.
pub fn restore(s: &Settings, cx: &App) -> (Option<DisplayId>, WindowBounds) {
    let display = cx.displays().into_iter().find(|d| d.uuid().is_ok_and(|u| u.to_string() == s.display)).map(|d| d.id());
    let bounds = Bounds::centered(display, size(px(s.window.0), px(s.window.1)), cx);
    (display, if s.maximized { WindowBounds::Maximized(bounds) } else { WindowBounds::Windowed(bounds) })
}

impl HeftApp {
    /// Part of the 100 ms timer: remember the window after it was moved or resized. Asks the
    /// system, so only then; a minimized window tells nothing and is asked once it is back.
    pub fn window_tick(&mut self, window: &Window, cx: &App) {
        if !self.win_moved || !window.is_visible() {
            return;
        }
        self.win_moved = false;
        let maximized = window.is_maximized();
        let normal = match window.window_bounds() {
            WindowBounds::Maximized(b) => Some(b.size),
            // macOS answers with the zoomed size here: the size from before stays.
            WindowBounds::Windowed(b) => (!maximized).then_some(b.size),
            WindowBounds::Fullscreen(_) => None,
        };
        let s = &mut self.settings;
        let size = normal.map_or(s.window, |z| (f32::from(z.width), f32::from(z.height)));
        let display = window.display(cx).and_then(|d| d.uuid().ok()).map_or(String::new(), |u| u.to_string());
        let resized = (size.0 - s.window.0).abs() > 1. || (size.1 - s.window.1).abs() > 1.;
        if resized || maximized != s.maximized || display != s.display {
            (s.window, s.maximized, s.display) = (size, maximized, display);
            s.save();
        }
    }
}
