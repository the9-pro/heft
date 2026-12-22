//! Start screen: drive cards with usage bars, recent folders, folder picker.
//! Cards appear at once; each drive is asked for its name and space on a thread
//! of its own, because a dead network drive answers after many seconds.

use crate::app::{HeftApp, P_ROOT, P_STATUS};
use crate::i18n::{Arg, t, tf};
use crate::state::share;
use crate::theme::{card, pal, tabular};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use heft_core::platform::{self, Drive, Volume};
use parking_lot::Mutex;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How often a start screen on show looks for new drives.
const RELIST: Duration = Duration::from_secs(3);
/// Opening a folder is only mentioned when it takes longer than this.
const SLOW_OPEN: Duration = Duration::from_millis(200);

#[derive(Clone, PartialEq)]
struct DriveCard {
    drive: Drive,
    /// What the drive last said about itself.
    volume: Option<Volume>,
    asking: bool,
}

/// A folder being opened: its disk has not answered yet.
pub struct Opening {
    path: PathBuf,
    since: Instant,
    shown: bool,
}

impl Opening {
    pub fn new(path: &Path) -> Self {
        Opening { path: path.to_path_buf(), since: Instant::now(), shown: false }
    }
}

type Answers = Arc<Mutex<Vec<(PathBuf, Option<Volume>)>>>;

#[derive(Default)]
pub struct StartUi {
    cards: Vec<DriveCard>,
    /// Put here by the asking threads, taken by the timer.
    answers: Answers,
    listed: Option<Instant>,
    listing: bool,
    /// Ask every drive again once the running listing is in.
    ask_all: bool,
    pub opening: Option<Opening>,
}

/// Drives from the core, with a fallback when it knows none.
fn list_drives() -> Vec<Drive> {
    let drives = platform::drives();
    if !drives.is_empty() || cfg!(windows) {
        return drives;
    }
    let mut mounts = vec![PathBuf::from("/")];
    if let Ok(rd) = std::fs::read_dir("/Volumes") {
        mounts.extend(rd.flatten().map(|e| e.path()).filter(|p| !p.is_symlink()));
    }
    let volume = |m: PathBuf| {
        let (total, free) = platform::disk_space(&m).unwrap_or((0, 0));
        Volume { name: m.to_string_lossy().into_owned(), mount_point: m, file_system: String::new(), total, free, removable: false }
    };
    mounts.into_iter().map(|m| Drive { mount_point: m.clone(), network: false, removable: false, volume: Some(volume(m)) }).collect()
}

fn ask(mount: PathBuf, answers: Answers) {
    std::thread::spawn(move || {
        let volume = platform::volume(&mount);
        answers.lock().push((mount, volume));
    });
}

impl HeftApp {
    /// List the drives; `all`: ask each one again, else only those that are new.
    pub fn load_drives(&mut self, all: bool, cx: &mut Context<Self>) {
        self.start.ask_all |= all;
        if self.start.listing {
            return;
        }
        self.start.listing = true;
        let task = cx.background_spawn(async move { list_drives() });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let drives = task.await;
            let _ = this.update(cx, |this, cx| this.set_drives(drives, cx));
        })
        .detach();
    }

    fn set_drives(&mut self, drives: Vec<Drive>, cx: &mut Context<Self>) {
        let s = &mut self.start;
        s.listing = false;
        s.listed = Some(Instant::now());
        let all = std::mem::take(&mut s.ask_all);
        let old = std::mem::take(&mut s.cards);
        for drive in drives {
            let known = old.iter().find(|c| c.drive.mount_point == drive.mount_point).cloned();
            let new = known.is_none();
            let mut card = known.unwrap_or(DriveCard { drive: drive.clone(), volume: None, asking: false });
            if drive.volume.is_some() {
                card.volume = drive.volume;
            } else if (all || new) && !card.asking {
                // One question at a time: a dead drive still owes the last answer.
                card.asking = true;
                ask(drive.mount_point, s.answers.clone());
            }
            s.cards.push(card);
        }
        if s.cards != old {
            self.touch(P_ROOT, cx);
        }
    }

    /// Part of the 100 ms timer: answers of the drives, new drives, a slow opening.
    pub fn start_tick(&mut self, cx: &mut Context<Self>) {
        let s = &mut self.start;
        let mut parts = 0;
        for (mount, volume) in std::mem::take(&mut *s.answers.lock()) {
            if let Some(c) = s.cards.iter_mut().find(|c| c.drive.mount_point == mount) {
                c.volume = volume;
                c.asking = false;
                parts = P_ROOT;
            }
        }
        if let Some(o) = s.opening.as_mut().filter(|o| !o.shown && o.since.elapsed() >= SLOW_OPEN) {
            o.shown = true;
            parts = P_ROOT | P_STATUS;
        }
        if parts != 0 {
            self.touch(parts, cx);
        }
        if self.scan.is_none() && self.start.listed.is_some_and(|at| at.elapsed() >= RELIST) {
            self.load_drives(false, cx);
        }
    }

    /// "Opening D:\Data…" while the disk of the folder takes its time.
    pub fn opening_text(&self) -> Option<String> {
        let o = self.start.opening.as_ref().filter(|o| o.shown)?;
        Some(tf("opening-folder", &[("path", Arg::Str(&o.path.display().to_string()))]))
    }

    pub fn render_start(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let (accent, hover) = (p.accent, p.hover);
        // No card for an empty card reader; a removable drive gets one when it has answered.
        let shown = self.start.cards.iter().filter(|c| c.volume.is_some() || c.drive.network || c.asking && !c.drive.removable);
        let cards = shown.enumerate().map(|(i, c)| {
            let mount = c.drive.mount_point.clone();
            let mount_text = mount.display().to_string();
            let short = mount_text.trim_end_matches('\\').to_string();
            let (name, sub, frac, space) = match &c.volume {
                Some(v) => {
                    let sub = if v.file_system.is_empty() || v.name == mount_text {
                        v.file_system.clone()
                    } else {
                        format!("{short}  ·  {}", v.file_system)
                    };
                    (v.name.clone(), sub, share(v.total.saturating_sub(v.free), v.total), crate::statusbar::free_of(v.free, v.total))
                }
                None => (short, String::new(), 0., t(if c.asking { "drive-reading" } else { "drive-unavailable" }).to_string()),
            };
            let dead = c.volume.is_none() && !c.asking;
            let bar_color = if frac > 0.9 { p.danger } else { p.accent.opacity(0.85) };
            card(&p)
                .id(("vol", i))
                .w(px(264.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(14.))
                .cursor_pointer()
                .when(dead, |el| el.opacity(0.55))
                .hover(move |s| s.border_color(accent.opacity(0.6)))
                .child(
                    h_flex()
                        .gap_3()
                        .child(
                            div()
                                .size(px(34.))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(8.))
                                .bg(p.accent.opacity(0.12))
                                .child(Icon::new(Ico::HardDrive).size_4().text_color(p.accent)),
                        )
                        .child(
                            v_flex()
                                .min_w_0()
                                .child(div().font_weight(FontWeight::SEMIBOLD).truncate().child(name))
                                .child(div().text_size(px(12.)).text_color(p.text2).truncate().child(sub)),
                        ),
                )
                .child(
                    div()
                        .h(px(4.))
                        .w_full()
                        .rounded_full()
                        .bg(p.track)
                        .child(div().h_full().w(relative(frac)).rounded_full().bg(bar_color)),
                )
                .child(div().text_size(px(12.)).text_color(p.text2).child(space))
                .on_click(cx.listener(move |this, _, _, cx| this.start_scan(mount.clone(), cx)))
        });
        let recent = self.settings.recent.iter().enumerate().map(|(i, path)| {
            let target = PathBuf::from(path);
            h_flex()
                .id(("recent", i))
                .h(px(30.))
                .px(px(10.))
                .gap_2()
                .rounded(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(Icon::new(Ico::Folder).size_4().text_color(p.folder))
                .child(div().truncate().text_color(p.text2).child(crate::i18n::shown(path).into_owned()))
                .on_click(cx.listener(move |this, _, _, cx| this.start_scan(target.clone(), cx)))
        });
        let has_recent = !self.settings.recent.is_empty();
        let heading = |text: &'static str| div().text_size(px(12.)).text_color(p.text3).child(t(text));
        let control = p.control;
        // Centred by margins, which give way: a list taller than the window scrolls from its start.
        v_flex().id("start").flex_1().min_h_0().overflow_y_scroll().items_center().font_features(tabular()).child(
            v_flex()
                .w_full()
                .flex_none()
                .my_auto()
                .max_w(px(864.))
                .gap(px(14.))
                .p(px(24.))
                .child(
                    h_flex()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .child(div().text_size(px(22.)).font_weight(FontWeight::SEMIBOLD).child(t("start-title")))
                                .child(div().text_color(p.text2).child(t("start-subtitle")))
                                .children(self.opening_text().map(|text| div().text_color(p.accent).truncate().child(text))),
                        )
                        .child(
                            h_flex()
                                .id("choose-start")
                                .h(px(32.))
                                .px(px(12.))
                                .gap_2()
                                .rounded(px(6.))
                                .border_1()
                                .border_color(p.border)
                                .cursor_pointer()
                                .hover(move |s| s.bg(control))
                                .child(Icon::new(Ico::FolderOpen).size_4().text_color(p.accent))
                                .child(t("toolbar-choose-folder"))
                                .on_click(cx.listener(|this, _, _, cx| this.choose_folder(cx))),
                        ),
                )
                .child(heading("start-volumes"))
                .child(h_flex().flex_wrap().gap(px(12.)).children(cards))
                .children(has_recent.then(|| heading("start-recent")))
                .children(has_recent.then(|| card(&p).p(px(4.)).flex().flex_col().children(recent))),
        )
    }
}
