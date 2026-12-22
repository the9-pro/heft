//! Removing items: the work on disk with its progress, and dropping what is gone from the tree.
//! Everything goes by path: a refresh may replace the tree, and with it every node id, while a big
//! folder is still on its way to the Recycle Bin. The dialogs before it are in `ai_confirm`.

use crate::ai_host::find_path;
use crate::app::{HeftApp, P_AI, P_HOVER, P_ROOT, P_STATUS, P_TABLE};
use crate::i18n::{Arg, error_text, shown, t, t_os, tf};
use crate::rows::Row;
use crate::theme::pal;
use gpui_kit::component::{WindowExt as _, v_flex};
use gpui_kit::component::button::Button;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use heft_core::{NodeId, Remover, Tree, elevate, platform};
use parking_lot::{Mutex, RwLock};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Removals at work in this process, which must not end before them.
static RUNNING: AtomicUsize = AtomicUsize::new(0);

struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.fetch_sub(1, Ordering::SeqCst);
    }
}

fn busy() -> bool {
    RUNNING.load(Ordering::SeqCst) > 0
}

/// Wait until nothing is being removed, `max` at most.
fn wait(max: Duration) {
    let t0 = Instant::now();
    while busy() && t0.elapsed() < max {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// What the person asked for that would cut a removal off halfway: it waits.
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Then {
    Close,
    Restart,
}

/// The window's side of removals.
pub struct Removal {
    /// Handed to the disk and not done yet.
    pub paths: HashSet<PathBuf>,
    /// Counted from when nothing was running.
    pub done: usize,
    pub total: usize,
    /// Bytes that went to the Recycle Bin, and what failed, for the notice at the end.
    binned: u64,
    failed: Vec<(PathBuf, String)>,
    /// Refused for lack of rights while the helper is there: the person is asked about them.
    denied: Vec<Denied>,
    asking_admin: Admin,
    /// What the notice about failures on the screen names.
    told: Option<Vec<PathBuf>>,
    results: Arc<Mutex<Vec<Done>>>,
    at: Instant,
    seq: u64,
    /// The confirmation of a removal is being prepared.
    pub asking: bool,
    /// Done once everything is removed, unless something failed.
    then: Option<Then>,
    /// The notice about `then` is not shown yet.
    tell: bool,
}

impl Default for Removal {
    fn default() -> Self {
        Removal {
            paths: HashSet::new(),
            done: 0,
            total: 0,
            binned: 0,
            failed: Vec::new(),
            denied: Vec::new(),
            asking_admin: Admin::Idle,
            told: None,
            results: Arc::default(),
            at: Instant::now(),
            seq: 0,
            asking: false,
            then: None,
            tell: false,
        }
    }
}

impl Removal {
    /// `path` or a folder it is in is being removed.
    pub fn holds(&self, path: &Path) -> bool {
        !self.paths.is_empty() && path.ancestors().any(|a| self.paths.contains(a))
    }

    /// `then` is to be done after the removals.
    pub fn waits(&self, then: Then) -> bool {
        self.then == Some(then)
    }

    /// Leave `then` to `removal_tick`, with a notice. False when nothing is being removed.
    pub fn put_off(&mut self, then: Then) -> bool {
        if !busy() && self.paths.is_empty() {
            return false;
        }
        self.then = Some(then);
        self.tell = true;
        true
    }

    /// `paths` are gone from the disk, whoever removed them: nothing more to say or ask about them.
    fn settle(&mut self, paths: &[PathBuf]) {
        let gone = |p: &Path| paths.iter().any(|g| p.starts_with(g));
        self.denied.retain(|d| !gone(&d.path));
        if let Some(told) = &mut self.told {
            told.retain(|p| !gone(p));
        }
    }
}

/// The notice that administrator rights are needed.
#[derive(Copy, Clone, Eq, PartialEq)]
enum Admin {
    Idle,
    /// To be shown when the running removals are done.
    Due,
    Shown,
    /// Closed without an answer.
    Left,
}

struct Done {
    path: PathBuf,
    /// Bytes that went to the Recycle Bin.
    binned: u64,
    result: Result<(), Failure>,
}

enum Failure {
    Told(String),
    NoRights(Denied),
}

#[derive(Clone)]
struct Denied {
    path: PathBuf,
    size: u64,
    permanent: bool,
    error: String,
}

/// How to remove; `admin`: in the elevated helper, after the person agreed to that for these items.
#[derive(Copy, Clone)]
struct How {
    permanent: bool,
    admin: bool,
}

/// `Ok(false)`: it was gone already.
fn remove_one(path: &Path, size: u64, how: How) -> Result<bool, Failure> {
    let How { permanent, admin } = how;
    let was_dir = platform::stat(path).is_ok_and(|m| m.is_dir());
    let r = crate::crash::guard(|| match (admin, permanent) {
        (true, _) => elevate::delete(path, !permanent),
        (false, true) => platform::delete_permanently(path),
        (false, false) => platform::trash(path),
    });
    let (e, denied, refused) = match r {
        Some(Ok(())) => return Ok(true),
        Some(Err(e)) => (error_text(&e), !admin && platform::needs_admin(&e) && elevate::helper_connected(), platform::refusal(&e).is_some()),
        None => (t("remove-failed-internal").to_string(), false, false),
    };
    if platform::gone(path) {
        return Ok(false);
    }
    // A folder is deleted file by file: any before the error are gone.
    let error = if permanent && was_dir && !refused { tf("remove-partial", &[("error", Arg::Str(&e))]) } else { e };
    Err(if denied { Failure::NoRights(Denied { path: path.into(), size, permanent, error }) } else { Failure::Told(error) })
}

fn is_bin_name(c: &std::ffi::OsStr) -> bool {
    if cfg!(windows) { c.eq_ignore_ascii_case("$Recycle.Bin") } else { c == ".Trash" || c == ".Trashes" }
}

/// `path` is the Recycle Bin / Trash or something in it.
pub fn in_bin(path: &Path) -> bool {
    path.iter().any(is_bin_name)
}

/// `path` is the bin itself: it is emptied, not deleted.
pub fn is_bin(path: &Path) -> bool {
    path.file_name().is_some_and(is_bin_name)
}

pub fn open_bin() {
    std::thread::spawn(|| {
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer").arg("shell:RecycleBinFolder").spawn();
        #[cfg(not(windows))]
        if let Some(home) = std::env::var_os("HOME") {
            let _ = std::process::Command::new("open").arg(PathBuf::from(home).join(".Trash")).spawn();
        }
    });
}

/// One notice of a kind at a time: a new one replaces the old.
struct BinNotice;
struct FailedNotice;
struct AdminNotice;
struct WaitNotice;

/// A notice with the button that opens the bin.
pub fn bin_notice(text: String) -> Notification {
    Notification::info(text)
        .id::<BinNotice>()
        .action(|_, _, cx| {
            Button::new("open-bin").label(t_os("remove-bin-open", "remove-bin-open-mac")).on_click(cx.listener(|note, _, window, cx| {
                open_bin();
                note.dismiss(window, cx);
            }))
        })
        .autohide(true)
}

fn failed_notice(failed: &[(PathBuf, String)], total: usize) -> Notification {
    const SHOWN: usize = 5;
    let mut list: String = failed.iter().take(SHOWN).map(|(p, e)| format!("\n{}: {e}", shown(&p.display().to_string()))).collect();
    if failed.len() > SHOWN {
        list.push_str("\n…");
    }
    let head = tf("remove-failed", &[("n", failed.len().into()), ("total", total.into())]);
    Notification::error(head + &list).id::<FailedNotice>().autohide(false)
}

/// Drop `path`, gone from the disk, from the tree. False when nothing there stands for it. Asks
/// the disk about a name that differs in letters from `path`: it can be another item.
pub fn drop_gone(tree: &RwLock<Tree>, remover: &Remover, path: &Path) -> bool {
    let found = {
        let t = tree.read();
        find_path(&t, path).map(|id| (id, t.path(id)))
    };
    found.is_some_and(|(id, at)| (at == path || platform::gone(&at)) && remover.remove(id, &at).is_some())
}

/// What to select once `sel` is gone: the next row beside it, else the one before, else nothing.
/// Never its folder: Delete pressed twice would take that one too.
fn neighbour(t: &Tree, rows: &[Row], sel: NodeId) -> Option<NodeId> {
    let mut top = sel;
    while let Some(p) = t.get(top).parent.filter(|p| t.is_removed(*p)) {
        top = p;
    }
    let ix = rows.iter().position(|r| r.id == top)?;
    let depth = rows[ix].depth;
    let beside = |r: &&Row| r.depth == depth && !t.is_removed(r.id);
    let after = rows[ix + 1..].iter().take_while(|r| r.depth >= depth).find(beside);
    after.or_else(|| rows[..ix].iter().rev().take_while(|r| r.depth >= depth).find(beside)).map(|r| r.id)
}

impl HeftApp {
    /// Trash (or delete) `items` (with their sizes) on a thread; `removal_tick` takes the results.
    pub fn remove_paths(&mut self, items: Vec<(PathBuf, u64)>, permanent: bool, cx: &mut Context<Self>) {
        self.remove_as(items, How { permanent, admin: false }, cx);
    }

    fn remove_as(&mut self, items: Vec<(PathBuf, u64)>, how: How, cx: &mut Context<Self>) {
        let r = &mut self.removal;
        let items: Vec<(PathBuf, u64)> = items.into_iter().filter(|(p, _)| !r.holds(p)).collect();
        if items.is_empty() {
            return;
        }
        if r.paths.is_empty() {
            (r.done, r.total, r.binned) = (0, 0, 0);
            r.failed.clear();
        }
        r.total += items.len();
        r.paths.extend(items.iter().map(|i| i.0.clone()));
        let results = r.results.clone();
        RUNNING.fetch_add(1, Ordering::SeqCst);
        let running = Running;
        std::thread::spawn(move || {
            let _running = running;
            for (path, size) in items {
                let result = remove_one(&path, size, how);
                let binned = if matches!(result, Ok(true)) && !how.permanent { size } else { 0 };
                results.lock().push(Done { path, binned, result: result.map(|_| ()) });
            }
        });
        // Moving a big folder to the Recycle Bin takes a while: show at once that it is going.
        self.mark_deleting(cx);
        self.touch(P_AI, cx);
    }

    /// Part of the 100 ms timer: take in what the disk is done with, a few times a second at most.
    pub fn removal_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let r = &mut self.removal;
        if r.told.as_ref().is_some_and(Vec::is_empty) {
            r.told = None;
            window.remove_notification::<FailedNotice>(cx);
        }
        match r.asking_admin {
            Admin::Due | Admin::Shown if r.denied.is_empty() => {
                r.asking_admin = Admin::Idle;
                window.remove_notification::<AdminNotice>(cx);
            }
            Admin::Left => {
                r.asking_admin = Admin::Idle;
                let left = std::mem::take(&mut r.denied);
                self.not_removed(left, window, cx);
            }
            _ => {}
        }
        let r = &mut self.removal;
        if let Some(then) = r.then {
            if std::mem::take(&mut r.tell) {
                let key = if then == Then::Close { "close-removing" } else { "restart-removing" };
                let text = tf(key, &[("n", r.paths.len().max(1).into())]);
                window.push_notification(Notification::info(text).id::<WaitNotice>().autohide(false), cx);
                self.touch(P_ROOT, cx);
                return;
            }
            // The tree and the snapshot take the last results in for a moment more.
            if !busy() && r.paths.is_empty() && r.at.elapsed() > Duration::from_millis(700) {
                r.then = None;
                if then == Then::Close {
                    return window.remove_window();
                }
                window.remove_notification::<WaitNotice>(cx);
                return self.restart(cx);
            }
        }
        let last = r.results.lock().len() == r.paths.len();
        if r.paths.is_empty() || !last && r.at.elapsed() < Duration::from_millis(400) {
            return;
        }
        let done = std::mem::take(&mut *r.results.lock());
        if done.is_empty() {
            return;
        }
        r.at = Instant::now();
        r.done += done.len();
        let mut gone = Vec::new();
        for d in done {
            r.paths.remove(&d.path);
            r.binned += d.binned;
            match d.result {
                Ok(()) => gone.push(d.path),
                Err(Failure::Told(e)) => r.failed.push((d.path, e)),
                Err(Failure::NoRights(d)) => {
                    r.denied.retain(|x| x.path != d.path);
                    r.denied.push(d);
                    r.asking_admin = Admin::Due;
                }
            }
        }
        if gone.is_empty() {
            self.mark_deleting(cx);
        } else {
            self.drop_removed(gone, cx);
        }
        self.touch(P_AI, cx);
        if self.removal.paths.is_empty() {
            self.removal_report(window, cx);
        }
    }

    fn removal_report(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let r = &mut self.removal;
        if r.binned > 0 {
            let size = crate::ai_panel::size_text(std::mem::take(&mut r.binned));
            let text = tf(if cfg!(target_os = "macos") { "remove-binned-mac" } else { "remove-binned" }, &[("size", Arg::Str(&size))]);
            window.push_notification(bin_notice(text), cx);
        }
        let (failed, total) = (std::mem::take(&mut r.failed), r.total);
        let due = r.asking_admin == Admin::Due && !r.denied.is_empty();
        // Not without telling: the window stays.
        if (!failed.is_empty() || due) && r.then.take().is_some() {
            window.remove_notification::<WaitNotice>(cx);
            self.touch(P_ROOT, cx);
        }
        if !failed.is_empty() {
            window.push_notification(failed_notice(&failed, total), cx);
            self.removal.told = Some(failed.into_iter().map(|f| f.0).collect());
        }
        if due {
            self.admin_notice(window, cx);
        }
    }

    /// `left` stay on the disk: say so, and why; a folder may have lost some of its files by now.
    fn not_removed(&mut self, left: Vec<Denied>, window: &mut Window, cx: &mut Context<Self>) {
        let failed: Vec<_> = left.into_iter().map(|d| (d.path, d.error)).collect();
        if !failed.is_empty() {
            window.push_notification(failed_notice(&failed, failed.len()), cx);
            self.removal.told = Some(failed.into_iter().map(|f| f.0).collect());
        }
    }

    /// Windows refused removals for lack of rights and the helper is there. A notice, not the question
    /// itself: that would take the keyboard, minutes after the click, from what the person types by then.
    fn admin_notice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.removal.asking_admin = Admin::Shown;
        let (ask, closed) = (cx.entity().downgrade(), cx.entity().downgrade());
        let text = tf("remove-admin-needed", &[("n", self.removal.denied.len().into())]);
        let note = Notification::warning(text)
            .id::<AdminNotice>()
            .action(move |_, _, cx| {
                let ask = ask.clone();
                Button::new("ask-admin").label(t("remove-admin-continue")).on_click(cx.listener(move |note, _, window, cx| {
                    let _ = ask.update(cx, |this, cx| {
                        this.removal.asking_admin = Admin::Idle;
                        let (permanent, binned): (Vec<_>, Vec<_>) = std::mem::take(&mut this.removal.denied).into_iter().partition(|d| d.permanent);
                        for items in [permanent, binned].into_iter().filter(|i| !i.is_empty()) {
                            this.ask_admin(items, window, cx);
                        }
                    });
                    note.dismiss(window, cx);
                }))
            })
            // Another notice cannot be shown from here: `removal_tick` does it.
            .on_close(move |_, cx| {
                let _ = closed.update(cx, |this, _| {
                    if this.removal.asking_admin == Admin::Shown {
                        this.removal.asking_admin = Admin::Left;
                    }
                });
            });
        window.push_notification(note, cx);
    }

    /// The helper was let in for reading, so ask before it removes anything.
    fn ask_admin(&mut self, items: Vec<Denied>, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let permanent = items[0].permanent;
            let paths = items.iter().map(|d| div().child(shown(&d.path.display().to_string()).into_owned()));
            let desc = v_flex()
                .gap(px(10.))
                .child(t(if permanent { "remove-admin-delete" } else { "remove-admin-trash" }))
                .child(v_flex().id("admin-list").max_h(px(200.)).overflow_y_scroll().text_color(pal(cx).text2).children(paths));
            let (this, items) = (this.clone(), items.clone());
            let (back, left) = (this.clone(), items.clone());
            alert
                .title(t("remove-admin-title"))
                .description(desc)
                .width(px(560.))
                .confirm()
                .ok_text(t("remove-admin-ok"))
                .cancel_text(t("cancel"))
                .on_ok(move |_, _, cx| {
                    let items = items.iter().map(|d| (d.path.clone(), d.size)).collect();
                    let _ = this.update(cx, |this, cx| this.remove_as(items, How { permanent, admin: true }, cx));
                    true
                })
                .on_cancel(move |_, window, cx| {
                    let _ = back.update(cx, |this, cx| this.not_removed(left.clone(), window, cx));
                    true
                })
        });
    }

    /// Look up the rows being removed in the tree shown now.
    pub fn mark_deleting(&mut self, cx: &mut Context<Self>) {
        self.removal.seq += 1;
        let paths: Vec<PathBuf> = self.removal.paths.iter().cloned().collect();
        let Some(scan) = self.scan.as_ref().filter(|_| !paths.is_empty()) else {
            if !self.deleting.is_empty() {
                self.deleting.clear();
                self.touch(P_TABLE, cx);
            }
            return;
        };
        let (tree, epoch, seq) = (scan.tree().clone(), self.scan_epoch, self.removal.seq);
        let task = cx.background_spawn(async move {
            let t = tree.read();
            paths.iter().filter_map(|p| find_path(&t, p)).collect::<HashSet<NodeId>>()
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let ids = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.scan_epoch == epoch && this.removal.seq == seq {
                    this.deleting = ids;
                    this.touch(P_TABLE, cx);
                }
            });
        })
        .detach();
    }

    /// `paths` are gone from the disk: drop them from the tree, the findings and the snapshot. The
    /// write lock is taken on a background thread so the UI never waits for it.
    pub fn drop_removed(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.removal.settle(&paths);
        let Some(scan) = &self.scan else { return };
        // The scan at work may have listed them before they went, or stand right before them.
        if self.snap.refresh.is_some() || !scan.is_finished() {
            self.snap.removed.extend(paths.iter().cloned());
        }
        let (tree, remover, epoch) = (scan.tree().clone(), scan.remover(), self.scan_epoch);
        let (rows, sel) = (self.rows.clone(), self.selected);
        let task = cx.background_spawn(async move {
            let mut any = false;
            for p in &paths {
                any |= drop_gone(&tree, &remover, p);
            }
            let t = tree.read();
            let new_sel = sel.filter(|s| (s.0 as usize) < t.len() && t.is_removed(*s)).map(|s| neighbour(&t, &rows, s));
            (paths, any, new_sel)
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let (paths, any, new_sel) = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.scan_epoch != epoch {
                    // The refresh replaced the tree meanwhile (or another folder was opened: nothing to find there).
                    return this.drop_removed(paths, cx);
                }
                if let Some(new) = new_sel.filter(|_| this.selected == sel) {
                    this.selected = new;
                    this.sel_ix = None;
                }
                this.ai_removed(&paths);
                this.mark_deleting(cx);
                this.request_disk(cx);
                if !any {
                    return;
                }
                // The counters in the status bar lost the removed subtree as well.
                if let (Some(scan), Some(root)) = (&this.scan, &this.root_path) {
                    let p = scan.progress();
                    if p.finished && !p.cancelled {
                        crate::snapshot::save_tree_soon(root, scan.tree().clone(), this.snap.taken, p.elapsed.as_millis() as u64);
                    }
                    if p.finished == this.progress.finished {
                        this.progress = p;
                    }
                }
                this.request_rows(cx);
                this.request_map(cx);
                this.refresh_stats(cx);
                this.touch(P_HOVER | P_STATUS | P_TABLE, cx);
            });
        })
        .detach();
    }

    /// The person closes the window. Ending the process would cut a removal off halfway, so the
    /// window stays until it is done; closing it again does not wait.
    pub fn may_close(&mut self) -> bool {
        self.removal.then == Some(Then::Close) || !self.removal.put_off(Then::Close)
    }

    /// The application ends in another way than by its window (Quit in the menu, a log-off).
    pub fn before_quit(&mut self) {
        self.save_findings();
        wait(Duration::from_secs(3));
        crate::snapshot::flush_for(Duration::from_secs(4));
    }
}
