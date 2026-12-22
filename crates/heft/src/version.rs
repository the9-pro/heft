//! The version shown in the title bar (`v0.1.0`, or `v0.1.0-dev · hash` for a
//! build not made from its release tag; see build.rs), and the offer to
//! restart when the exe on disk was replaced by a newer one (the updater or
//! tools\install.ps1 swaps it while Heft runs). The restart opens the same
//! folder, from its snapshot.

use crate::app::{HeftApp, P_ROOT};
use crate::removal::Then;
use crate::i18n::{Arg, t, tf};
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime};

/// The Cargo.toml version, `0.1.0`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// What updates compare with: `0.1.0` for a release build, `0.1.0-dev` otherwise.
pub const SEMVER: &str = env!("HEFT_SEMVER");
pub const RELEASE: bool = SEMVER.len() == VERSION.len();
const GIT: &str = env!("HEFT_GIT");
const BUILT: &str = env!("HEFT_BUILT");
const EVERY: Duration = Duration::from_secs(5);

/// The exe this process was started from and its modification time then.
static EXE: OnceLock<Option<(PathBuf, SystemTime)>> = OnceLock::new();

/// Call first thing in main, before an update can replace the file.
pub fn init() {
    EXE.get_or_init(|| {
        let p = std::env::current_exe().ok()?;
        let m = std::fs::metadata(&p).ok()?.modified().ok()?;
        Some((p, m))
    });
}

fn exe() -> Option<&'static (PathBuf, SystemTime)> {
    EXE.get().and_then(Option::as_ref)
}

/// The exe this process was started from (an update puts the new one there).
pub fn exe_path() -> Option<&'static std::path::Path> {
    exe().map(|(p, _)| p.as_path())
}

/// True when a newer file sits where this process's exe was.
pub fn replaced() -> bool {
    let Some((p, then)) = exe() else { return false };
    std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|now| now > *then)
}

/// `v0.1.0`, or `v0.1.0-dev · 1a2b3c4` for a development build.
pub fn label() -> String {
    if RELEASE || GIT.is_empty() { format!("v{SEMVER}") } else { format!("v{SEMVER} · {GIT}") }
}

/// The commit and the build time, for the tooltip and the About page.
pub fn build() -> String {
    let built = crate::i18n::datetime(BUILT.parse().unwrap_or(0));
    format!("{} · {built}", if GIT.is_empty() { "dev" } else { GIT })
}

#[derive(Default)]
pub struct VerUi {
    /// A newer exe is in place.
    pub ready: bool,
    checked: Option<Instant>,
    busy: bool,
    pub restart: Restart,
}

/// Put off by a running removal it is `Then::Restart` of `removal`.
#[derive(Clone, Default, PartialEq)]
pub enum Restart {
    #[default]
    No,
    Going,
    /// The new exe did not start; this copy keeps running.
    Failed(String),
}

impl HeftApp {
    /// Part of the 100 ms timer: look at the exe every few seconds, off the UI thread.
    pub fn version_tick(&mut self, cx: &mut Context<Self>) {
        let v = &mut self.ver;
        if v.ready || v.busy || v.checked.is_some_and(|at| at.elapsed() < EVERY) {
            return;
        }
        v.busy = true;
        v.checked = Some(Instant::now());
        let task = cx.background_spawn(async move { crate::crash::guard(replaced).unwrap_or(false) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let ready = task.await;
            let _ = this.update(cx, |this, cx| {
                this.ver.busy = false;
                if ready {
                    this.ver.ready = true;
                    this.touch(P_ROOT, cx);
                }
            });
        })
        .detach();
    }

    /// Start the new exe on the same folder and quit, once nothing is being removed and the snapshot
    /// and the findings are written.
    pub fn restart(&mut self, cx: &mut Context<Self>) {
        if self.ver.restart == Restart::Going {
            return;
        }
        self.touch(P_ROOT, cx);
        if self.removal.put_off(Then::Restart) {
            return;
        }
        let Some((exe, _)) = exe() else { return };
        self.ver.restart = Restart::Going;
        let root = self.root_path.clone();
        self.save_findings();
        let written = cx.background_spawn(async { crate::snapshot::flush() });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            written.await;
            // The window was in use meanwhile: a removal may have begun.
            let go = this.update(cx, |this, cx| {
                let wait = this.removal.put_off(Then::Restart);
                if wait {
                    this.ver.restart = Restart::No;
                    this.touch(P_ROOT, cx);
                }
                !wait
            });
            if !go.unwrap_or(false) {
                return;
            }
            let start = async move {
                // This start is not a crash restart, whatever started the present process.
                std::process::Command::new(exe).args(root).env_remove(crate::crash_mark::RESTARTED).spawn().map(drop)
            };
            match cx.background_executor().spawn(start).await {
                // The window only: main.rs quits once a command of Explorer's menu, if any, is through.
                Ok(()) => cx.update(|cx| {
                    for w in cx.windows() {
                        let _ = w.update(cx, |_, window, _| window.remove_window());
                    }
                }),
                // An antivirus or a policy may refuse the new exe: say so on the About page.
                Err(e) => {
                    eprintln!("[update] restart failed: {e}");
                    let _ = this.update(cx, |this, cx| {
                        this.ver.restart = Restart::Failed(e.to_string());
                        this.upd.open = true;
                        this.touch(P_ROOT, cx);
                    });
                }
            }
        })
        .detach();
    }

    /// Title bar: the build, and the restart offer when there is a newer one.
    pub fn render_version(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let dot = self.update_dot();
        let tip = match &self.upd.latest {
            Some(m) if dot => tf("version-new-tip", &[("version", Arg::Str(&m.version))]),
            _ => tf("version-tip", &[("build", Arg::Str(&build()))]),
        };
        let (hover, accent) = (p.hover, p.accent);
        let mut el = h_flex().gap_2().flex_none().child(
            h_flex()
                .id("version")
                .gap_1()
                .px(px(5.))
                .h(px(20.))
                .rounded(px(4.))
                .text_size(px(11.))
                .text_color(p.text3)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(label())
                .when(dot, |el| el.child(div().size(px(6.)).rounded_full().bg(accent)))
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_about(cx))),
        );
        if self.ver.ready {
            let accent = p.accent;
            el = el.child(
                h_flex()
                    .id("update")
                    .h(px(20.))
                    .px(px(8.))
                    .gap_1p5()
                    .rounded_full()
                    .bg(accent.opacity(0.12))
                    .text_size(px(11.))
                    .text_color(accent)
                    .cursor_pointer()
                    .hover(move |s| s.bg(accent.opacity(0.22)))
                    .child(Icon::new(Ico::RefreshCw).size_3())
                    .child(match self.ver.restart {
                        Restart::Going => t("version-restarting"),
                        _ if self.removal.waits(Then::Restart) => t("version-restart-waiting"),
                        _ => t("version-restart"),
                    })
                    .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
            );
        }
        el
    }
}
