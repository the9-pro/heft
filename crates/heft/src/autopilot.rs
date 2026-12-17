//! HEFT_AUTOPILOT=1: a scripted session without a human, for measuring.
//!
//! While the scan runs, and for two more rounds after it ends, the script
//! expands the largest folders, scrolls, re-sorts, switches modes, moves the
//! selection and sweeps the pointer over the treemap, then quits.
//! Input goes through the same paths as real input: scroll and pointer events
//! are dispatched to the window, keys are dispatched as actions.

use crate::actions::{SelectDown, SelectPageDown, SelectUp};
use crate::app::HeftApp;
use crate::perf;
use crate::state::Mode;
use gpui_kit::*;
use heft_core::SortKey;
use std::time::{Duration, Instant};

type Cx = AsyncWindowContext;

async fn wait(cx: &mut Cx, ms: u64) {
    cx.background_executor().timer(Duration::from_millis(ms)).await;
}

fn with(this: &WeakEntity<HeftApp>, cx: &mut Cx, f: impl FnOnce(&mut HeftApp, &mut Window, &mut Context<HeftApp>)) -> bool {
    let _slow = perf::Slow::new("autopilot step");
    this.update_in(cx, f).is_ok()
}

/// Dispatch input to the window while no entity is being updated, as the platform does.
fn input(this: &WeakEntity<HeftApp>, cx: &mut Cx, f: impl FnOnce((f32, f32), f32, &mut Window, &mut App)) {
    let Some(app) = this.upgrade() else { return };
    let _slow = perf::Slow::new("autopilot input");
    let _ = cx.update(|window, cx| {
        let (size, tm) = {
            let a = app.read(cx);
            (a.win_size, a.settings.treemap_height)
        };
        f(size, tm, window, cx);
    });
}

/// Measures how long the UI thread takes to pick up a posted task.
pub fn start_stall_probe(cx: &mut Context<HeftApp>) {
    cx.spawn(async move |_, cx: &mut AsyncApp| {
        loop {
            let posted = cx
                .background_spawn({
                    let ex = cx.background_executor().clone();
                    async move {
                        ex.timer(Duration::from_millis(5)).await;
                        Instant::now()
                    }
                })
                .await;
            perf::stall(posted.elapsed());
        }
    })
    .detach();
}

/// HEFT_AUTOPILOT=menu: once the scan ends, zoom the map with a double click,
/// right-click the second row and leave the app running, to check the native context menu by hand or from a script.
fn menu_probe(window: &mut Window, cx: &mut Context<HeftApp>) {
    cx.spawn_in(window, async move |this: WeakEntity<HeftApp>, cx: &mut Cx| {
        loop {
            wait(cx, 200).await;
            let mut finished = false;
            if !with(&this, cx, |app, _, _| finished = app.scan.as_ref().is_some_and(|s| s.is_finished())) {
                return;
            }
            if finished {
                break;
            }
        }
        wait(cx, 800).await;
        // Double click a block of the map: it zooms into that directory.
        input(&this, cx, |(_, h), _, window, cx| {
            let (position, modifiers) = (point(px(300.), px(h - 150.)), Modifiers::default());
            let button = MouseButton::Left;
            for click_count in [1, 2] {
                window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position, modifiers, click_count, first_mouse: false }), cx);
                window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers, click_count }), cx);
            }
        });
        wait(cx, 800).await;
        input(&this, cx, |_, _, window, cx| {
            let (position, modifiers) = (point(px(300.), px(160.)), Modifiers::default());
            let button = MouseButton::Right;
            window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
            window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
        });
    })
    .detach();
}

pub fn start(window: &mut Window, cx: &mut Context<HeftApp>) {
    if std::env::var("HEFT_AUTOPILOT").as_deref() == Ok("menu") {
        return menu_probe(window, cx);
    }
    cx.spawn_in(window, async move |this: WeakEntity<HeftApp>, cx: &mut Cx| {
        wait(cx, 600).await;
        let mut rounds_after = 0;
        let mut round = 0;
        loop {
            let mut finished = true;
            if !with(&this, cx, |app, _, _| finished = app.scan.as_ref().is_some_and(|s| s.is_finished())) {
                return;
            }
            perf::scanning(!finished);
            if finished {
                rounds_after += 1;
                if rounds_after > 2 {
                    break;
                }
            }
            run_round(&this, cx, round).await;
            round += 1;
        }
        let _ = this.update_in(cx, |app, _, cx| {
            let nodes = app.scan.as_ref().map_or(0, |s| s.tree().read().len());
            perf::note(format!("nodes={nodes} rows={} rounds={round}", app.rows.len()));
            perf::finish();
            cx.quit();
        });
    })
    .detach();
}

async fn run_round(this: &WeakEntity<HeftApp>, cx: &mut Cx, round: usize) {
    // Expand the first collapsed folder five times: with size sorting that
    // walks down the largest branch.
    perf::phase("expand");
    for _ in 0..5 {
        with(this, cx, |app, _, cx| {
            if let Some(r) = app.rows.iter().find(|r| r.expandable && !r.expanded) {
                let id = r.id;
                app.toggle(id, cx);
            }
        });
        wait(cx, 150).await;
    }

    perf::phase("scroll");
    for i in 0..60 {
        let dy = if i < 30 { -360. } else { 360. };
        input(this, cx, |size, _, window, cx| {
            let pos = point(px(size.0 * 0.4), px(160.));
            window.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: pos,
                    delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                    modifiers: Modifiers::default(),
                    touch_phase: TouchPhase::Moved,
                    source: ScrollSource::Pointer,
                }),
                cx,
            );
        });
        wait(cx, 16).await;
    }

    perf::phase("sort");
    for key in [SortKey::Name, SortKey::Files, SortKey::Size] {
        with(this, cx, |app, _, cx| app.sort_by(key, cx));
        wait(cx, 200).await;
    }
    with(this, cx, |app, _, cx| {
        if !app.settings.descending {
            app.sort_by(SortKey::Size, cx);
        }
    });
    wait(cx, 100).await;

    perf::phase("mode");
    for m in [Mode::Allocated, Mode::Files, Mode::Percent, Mode::Size] {
        with(this, cx, |app, _, cx| app.set_mode(m, cx));
        wait(cx, 150).await;
    }

    perf::phase("keys");
    with(this, cx, |app, window, cx| app.focus.focus(window, cx));
    for i in 0..60 {
        input(this, cx, |_, _, window, cx| {
            let a: Box<dyn Action> = match i {
                0..40 => Box::new(SelectDown),
                40..44 => Box::new(SelectPageDown),
                _ => Box::new(SelectUp),
            };
            window.dispatch_action(a, cx);
        });
        wait(cx, 16).await;
    }

    perf::phase("hover");
    for i in 0..90 {
        input(this, cx, |(w, h), tm_h, window, cx| {
            let top = h - 30. - tm_h + 40.;
            let f = i as f32 / 90.;
            let pos = point(px(24. + (w - 48.) * f), px(top + (h - 76. - top) * (0.5 + 0.45 * (f * 9.).sin())));
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent { position: pos, pressed_button: None, modifiers: Modifiers::default() }),
                cx,
            );
        });
        wait(cx, 16).await;
    }

    // Every other round collapse the root's children again so the next round re-expands.
    if round % 2 == 1 {
        perf::phase("collapse");
        with(this, cx, |app, _, cx| app.collapse_all(cx));
        wait(cx, 200).await;
    }
    perf::phase("rest");
    wait(cx, 300).await;
}
