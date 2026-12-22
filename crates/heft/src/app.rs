//! Main view state: owns the scan, selection, the latest built rows and treemap.
//!
//! Nothing here walks the tree on the UI thread: rows, treemap layout and
//! statistics are built by background jobs (see `jobs`) and swapped in.
//! The window is split into cached parts (see `parts`); state changes notify
//! only the parts they affect.

use crate::parts::{Part, PartKind, Parts};
use crate::rows::{Row, RowData, SortCache, Totals};
use crate::state::Settings;
use crate::tm_layout::TmLayout;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;
use heft_core::platform;
use heft_core::{ExtStat, NodeId, Progress, Scan, ScanOptions, Tree};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const P_ROOT: u8 = 1;
pub const P_TOOLBAR: u8 = 2;
pub const P_TABLE: u8 = 4;
pub const P_MAP: u8 = 8;
pub const P_HOVER: u8 = 16;
pub const P_STATUS: u8 = 32;
pub const P_AI: u8 = 64;
pub const P_ALL: u8 = 127;

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Tab {
    Tree,
    TopFiles,
    Extensions,
}

/// Privileged access (the elevated helper) state shown in the status bar.
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Elev {
    Idle,
    Waiting,
    /// Access is there, the failed folders are read once the running scan ends.
    Queued,
    Reading,
    Done,
    Declined,
    /// The helper did not start, though the user did not decline.
    Failed,
    /// An update waits for a restart: the helper would be the new version.
    Restart,
}

/// What the scan has produced so far; a cheap stand-in for the tree generation.
pub type Sig = (u64, u64, u64, bool);

pub struct HeftApp {
    pub me: EntityId,
    pub parts: Parts,
    pub settings: Settings,
    pub scan: Option<Scan>,
    pub root_path: Option<PathBuf>,
    /// The root is not there or its drive is not connected (see `missing`).
    pub root_missing: bool,
    pub progress: Progress,
    pub disk: Option<(u64, u64)>,
    pub start: crate::start::StartUi,
    disk_seq: u64,
    pub expanded: Arc<HashSet<NodeId>>,
    /// Folders opened (true) or closed by hand under a filter (see `rows::walk_filtered`).
    pub toggled: Arc<HashMap<NodeId, bool>>,
    // Rows: the latest finished background build.
    pub rows: Arc<Vec<Row>>,
    pub sel_ix: Option<usize>,
    pub root_totals: Totals,
    /// `rows` are those of the finished tree: when there are none, there is nothing to show.
    pub rows_done: bool,
    pub rows_seq: u64,
    pub rows_latest: Arc<AtomicU64>,
    pub rows_cache: Arc<Mutex<SortCache>>,
    pub rows_sig: Sig,
    pub rows_at: Instant,
    pub scroll_to_sel: Option<ScrollStrategy>,
    /// Data of the rows painted last, reused when the tree is locked.
    pub vis: Vec<RowData>,
    pub vis_range: std::ops::Range<usize>,
    /// Last known data of every row shown during this scan. Painted instead of
    /// placeholders when the scanner holds the tree at the moment of a repaint.
    pub seen: std::collections::HashMap<NodeId, RowData>,
    pub need_fill: bool,
    pub selected: Option<NodeId>,
    /// Rows whose removal is running on disk (shown dimmed until it ends).
    pub deleting: std::collections::HashSet<NodeId>,
    pub removal: crate::removal::Removal,
    pub scroll: UniformListScrollHandle,
    pub focus: FocusHandle,
    pub filter: Entity<InputState>,
    pub filter_text: String,
    pub tab: Tab,
    pub top_files: Vec<(NodeId, u64, String)>,
    pub exts: Vec<ExtStat>,
    pub stats_sig: Option<Sig>,
    /// A statistics job is running / another one is wanted when it returns.
    stats_busy: bool,
    stats_again: bool,
    pub col_drag: Option<(usize, f32, f32)>,
    pub split_drag: Option<(f32, f32)>,
    // Treemap.
    pub map_root: Option<NodeId>,
    pub tm: Option<Arc<TmLayout>>,
    /// The transition from the previous map to `tm`, while it runs.
    pub tm_anim: Option<crate::tm_anim::TmAnim>,
    /// Child order kept between the layouts of a running scan.
    pub tm_order: Arc<Mutex<crate::tm_layout::Order>>,
    /// A map job is running / another one is wanted when it returns.
    pub tm_busy: bool,
    pub tm_again: bool,
    /// Exact legend totals (three metrics) per (map root, tree generation).
    pub legend_cache: Arc<Mutex<Vec<((NodeId, u64), [[u64; 11]; 3])>>>,
    pub legend_busy: bool,
    /// Device pixels per logical pixel, for rasterising the map.
    pub scale: f32,
    pub tm_sig: Sig,
    pub tm_at: Instant,
    /// Window position and size of the map area, from its last paint.
    pub tm_bounds: Option<Bounds<Pixels>>,
    pub hover: Option<(usize, Point<Pixels>)>,
    pub hover_path: String,
    pub win_size: (f32, f32),
    /// The window was moved or resized since `window_tick` looked.
    pub win_moved: bool,
    /// Bumped by every start_scan; background results carrying NodeIds check it.
    pub scan_epoch: u64,
    /// The window is minimised or otherwise not on screen: rows and the map wait.
    pub hidden: bool,
    pub elev: Elev,
    pub elev_at: Instant,
    /// Re-read the failed folders as soon as the running scan ends.
    pub pending_rescan: bool,
    start_seq: u64,
    pub native_menu: bool,
    /// The row (in the scan of that epoch) the system has no menu for: ours is shown there.
    pub own_menu_for: Option<(u64, NodeId)>,
    /// Items being watched after an Explorer menu command, see `watch_gone`.
    pub watched: HashSet<PathBuf>,
    status_sig: Sig,
    status_at: Instant,
    pub pulse: u8,
    pub ai: crate::ai::AiUi,
    pub snap: crate::snapshot::SnapUi,
    pub ver: crate::version::VerUi,
    pub upd: crate::update_ui::UpdUi,
    _poll: Task<()>,
    _chat_poll: Task<()>,
    _subs: Vec<Subscription>,
}

impl HeftApp {
    pub fn new(start: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder(crate::i18n::t("search-placeholder")));
        let sub = cx.subscribe(&filter, |this: &mut Self, input, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                this.filter_text = heft_core::fold_name(&input.read(cx).value());
                this.refilter(cx);
            }
        });
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            crate::theme::sync(window, cx);
            // The map image has the palette baked in.
            this.request_map(cx);
            this.touch(P_ALL, cx);
        });
        // Space was freed or taken in another window meanwhile.
        let activation = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.request_disk(cx);
            }
        });
        let quit = cx.on_app_quit(|this, _| {
            this.before_quit();
            async {}
        });
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| weak.update(cx, |this, _| this.may_close()).unwrap_or(true));
        let moved = cx.observe_window_bounds(window, |this, _, _| this.win_moved = true);
        let poll = cx.spawn_in(window, async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
            loop {
                cx.background_executor().timer(Duration::from_millis(100)).await;
                let alive = this.update_in(cx, |this, window, cx| {
                    this.hidden = !window.is_visible();
                    this.window_tick(window, cx);
                    this.tick(cx);
                    this.removal_tick(window, cx);
                    if let Some(folder) = crate::crash_mark::take_left_out() {
                        let log = crate::crash::log_path().display().to_string();
                        let text = crate::i18n::tf("crash-folder-left-out", &[("folder", crate::i18n::Arg::Str(&folder)), ("log", crate::i18n::Arg::Str(&log))]);
                        window.push_notification(gpui_kit::component::notification::Notification::warning(text).autohide(false), cx);
                    }
                    // A background job or thread panicked and was caught: say so, the rest goes on.
                    if let Some(e) = crate::crash::take_caught() {
                        let log = crate::crash::log_path();
                        window.push_notification(
                            crate::i18n::tf("internal-error", &[("error", crate::i18n::Arg::Str(&e)), ("log", crate::i18n::Arg::Str(&log.display().to_string()))]),
                            cx,
                        );
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let weak = cx.weak_entity();
        let mut part = |kind| cx.new(|_| Part { app: weak.clone(), kind });
        let parts = Parts {
            toolbar: part(PartKind::Toolbar),
            table: part(PartKind::Table),
            map: part(PartKind::Map),
            hover: part(PartKind::Hover),
            status: part(PartKind::Status),
            ai: part(PartKind::Ai),
        };
        let mut settings = Settings::load();
        if std::env::var_os("HEFT_AI_DEMO").is_some() {
            settings.ai_panel = true;
            settings.spotlight = std::env::var("HEFT_AI_VIEW").is_ok_and(|v| v == "spotlight");
        }
        let now = Instant::now();
        let (ai, ai_subs) = crate::ai::AiUi::new(window, cx);
        let chat_poll = crate::ai_chat::start_sync(cx);
        let mut app = HeftApp {
            me: cx.entity_id(),
            parts,
            win_size: settings.window,
            win_moved: false,
            settings,
            scan: None,
            root_path: None,
            root_missing: false,
            progress: Progress::default(),
            disk: None,
            start: Default::default(),
            disk_seq: 0,
            expanded: Arc::default(),
            toggled: Arc::default(),
            rows: Arc::default(),
            sel_ix: None,
            root_totals: Totals::default(),
            rows_done: false,
            rows_seq: 0,
            rows_latest: Arc::default(),
            rows_cache: Arc::default(),
            rows_sig: Sig::default(),
            rows_at: now,
            scroll_to_sel: None,
            vis: Vec::new(),
            vis_range: 0..0,
            seen: Default::default(),
            need_fill: false,
            selected: None,
            deleting: Default::default(),
            removal: Default::default(),
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
            filter,
            filter_text: String::new(),
            tab: Tab::Tree,
            top_files: Vec::new(),
            exts: Vec::new(),
            stats_sig: None,
            stats_busy: false,
            stats_again: false,
            col_drag: None,
            split_drag: None,
            map_root: None,
            tm: None,
            tm_anim: None,
            tm_order: Arc::default(),
            tm_busy: false,
            tm_again: false,
            legend_cache: Arc::default(),
            legend_busy: false,
            scale: window.scale_factor(),
            tm_sig: Sig::default(),
            tm_at: now,
            tm_bounds: None,
            hover: None,
            hover_path: String::new(),
            scan_epoch: 0,
            hidden: false,
            elev: Elev::Idle,
            elev_at: now,
            pending_rescan: false,
            start_seq: 0,
            native_menu: cfg!(windows),
            own_menu_for: None,
            watched: HashSet::new(),
            status_sig: Sig::default(),
            status_at: now,
            pulse: 0,
            ai,
            snap: Default::default(),
            ver: Default::default(),
            upd: Default::default(),
            _poll: poll,
            _chat_poll: chat_poll,
            _subs: std::iter::once(sub).chain([appearance, activation, quit, moved]).chain(ai_subs).collect(),
        };
        app.load_drives(true, cx);
        match start {
            Some(p) => app.start_scan(p, cx),
            None => app.open_last(cx),
        }
        if crate::perf::on() {
            crate::autopilot::start_stall_probe(cx);
        }
        if std::env::var_os("HEFT_AUTOPILOT").is_some() {
            crate::autopilot::start(window, cx);
        }
        app
    }

    /// Re-render the given parts (and nothing else).
    pub fn touch(&self, parts: u8, cx: &mut App) {
        let p = &self.parts;
        for (bit, id) in [
            (P_ROOT, self.me),
            (P_TOOLBAR, p.toolbar.entity_id()),
            (P_TABLE, p.table.entity_id()),
            (P_MAP, p.map.entity_id()),
            (P_HOVER, p.hover.entity_id()),
            (P_STATUS, p.status.entity_id()),
            (P_AI, p.ai.entity_id()),
        ] {
            if parts & bit != 0 {
                cx.notify(id);
            }
        }
    }

    /// Run `f` on the tree without blocking: `None` when a writer holds it.
    pub fn try_tree<R>(&self, f: impl FnOnce(&Tree) -> R) -> Option<R> {
        let guard = self.scan.as_ref()?.tree().try_read();
        if guard.is_none() {
            crate::perf::lock_miss();
        }
        guard.map(|t| f(&t))
    }

    /// For rare user actions (open, copy path, reveal): wait for the tree, but only briefly.
    pub fn with_tree<R>(&self, f: impl FnOnce(&Tree) -> R) -> Option<R> {
        let t0 = Instant::now();
        let guard = self.scan.as_ref()?.tree().try_read_for(Duration::from_millis(40));
        crate::perf::lock_wait(t0.elapsed());
        guard.map(|t| f(&t))
    }

    /// Open `path`: from its snapshot when there is one (refreshed in the
    /// background), else scan it. Resolving the path asks the disk, which can
    /// take seconds on a sleeping drive or a dead network share, so that is
    /// done in the background, with reading the snapshot, and the scan
    /// starts when the answer is there.
    pub fn start_scan(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.open_root(path, true, cx);
    }

    /// At start without a folder: the last one, when it has a snapshot.
    fn open_last(&mut self, cx: &mut Context<Self>) {
        let Some(last) = self.settings.recent.first().map(PathBuf::from) else { return };
        if crate::crash_mark::skips(&last) {
            return;
        }
        let task = cx.background_spawn(async move { crate::snapshot::exists(&last).then_some(last) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Some(p) = task.await {
                let _ = this.update(cx, |this, cx| {
                    if this.scan.is_none() && this.start_seq == 0 {
                        this.start_scan(p, cx);
                    }
                });
            }
        })
        .detach();
    }

    /// `kept`: use the snapshot and the saved findings of the root.
    fn open_root(&mut self, path: PathBuf, kept: bool, cx: &mut Context<Self>) {
        self.start_seq += 1;
        let seq = self.start_seq;
        self.start.opening = Some(crate::start::Opening::new(&path));
        let task = cx.background_spawn(async move {
            let path = platform::real_path(&path).unwrap_or(path);
            // A file (dropped onto the window): scan the folder it is in.
            let path = match path.parent() {
                Some(dir) if path.is_file() => dir.to_path_buf(),
                _ => path,
            };
            // A snapshot that cannot even be read without a panic: scan as if there was none.
            let kept = if kept { crate::crash::guard(|| crate::snapshot::open(&path, true)).unwrap_or_default() } else { Default::default() };
            let missing = crate::missing::is_missing(&path);
            (path, kept, missing)
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let (path, kept, missing) = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.start_seq == seq {
                    this.root_missing = missing;
                    this.begin_scan(path, kept, cx);
                } else if let Some((scan, _)) = kept.scan {
                    drop_in_background(Some(scan));
                }
            });
        })
        .detach();
    }

    fn begin_scan(&mut self, path: PathBuf, kept: crate::snapshot::Opened, cx: &mut Context<Self>) {
        self.start.opening = None;
        // Does no I/O on this thread, and the root is always node 0.
        let (scan, meta) = match kept.scan {
            Some((scan, meta)) => (scan, Some(meta)),
            None => (Scan::start(path.clone(), ScanOptions::default()), None),
        };
        self.progress = scan.progress();
        let root = NodeId(0);
        drop_in_background(self.scan.replace(scan));
        if self.root_path.replace(path.clone()).as_ref() != Some(&path) {
            self.settings.findings_only = false;
            self.ai_forget();
        }
        crate::crash::set_root(Some(path.clone()));
        // A path that is not there is not worth the list; one already in it may come back.
        if !self.root_missing {
            self.settings.push_recent(&path);
            self.settings.save();
        }
        self.expanded = Arc::new(HashSet::from([root]));
        self.toggled = Arc::default();
        self.selected = Some(root);
        self.sel_ix = Some(0);
        self.seen.clear();
        self.rows = Arc::new(vec![Row { id: root, depth: 0, expandable: false, expanded: false }]);
        self.rows_done = false;
        self.rows_cache = Arc::default();
        // A new scan starts at generation 0 again: old totals must not match.
        self.legend_cache = Arc::default();
        self.pending_rescan = false;
        self.vis.clear();
        self.vis_range = 0..0;
        self.top_files.clear();
        self.exts.clear();
        self.stats_sig = None;
        self.scan_epoch += 1;
        // Ids of the old tree would mark other rows of the new one.
        self.deleting.clear();
        self.map_root = None;
        self.set_tm(None, None, cx);
        self.disk = None;
        self.elev = Elev::Idle;
        self.rows_sig = Sig::default();
        self.tm_sig = Sig::default();
        self.ai.marks = Arc::default();
        self.ai.show = None;
        drop_in_background(self.snap.refresh.take());
        let taken = meta.as_ref().map(|m| m.taken);
        self.snap = crate::snapshot::SnapUi { shown: taken, taken: taken.unwrap_or(0), ..Default::default() };
        self.ai_sync_scan();
        if let Some(f) = &kept.findings {
            if self.ai.hub.restore_findings(f) {
                self.snap.offer = kept.offer;
            }
        }
        if meta.is_some() {
            self.snap.log_shown = true;
            self.snap.refresh = Some(Scan::start(path, ScanOptions::default()));
            self.ai_scan_finished(cx);
        }
        self.mark_deleting(cx);
        self.request_disk(cx);
        self.request_rows(cx);
        self.request_map(cx);
        self.touch(P_ALL, cx);
    }

    /// Free space of the volume, asked in the background; the latest question wins.
    pub fn request_disk(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.root_path.clone() else { return };
        self.disk_seq += 1;
        let seq = self.disk_seq;
        let disk = cx.background_spawn(async move { platform::disk_space(&path) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let d = disk.await;
            let _ = this.update(cx, |this, cx| {
                if this.disk_seq == seq && this.disk != d {
                    this.disk = d;
                    this.touch(P_STATUS, cx);
                }
            });
        })
        .detach();
    }

    /// Back to the start screen with the volume cards (refreshed).
    pub fn go_home(&mut self, cx: &mut Context<Self>) {
        self.start_seq += 1;
        self.start.opening = None;
        drop_in_background(self.scan.take());
        drop_in_background(self.snap.refresh.take());
        self.snap = Default::default();
        self.root_path = None;
        self.ai_forget();
        self.deleting.clear();
        self.disk_seq += 1;
        crate::crash::set_root(None);
        self.scan_epoch += 1;
        self.rows = Arc::default();
        self.seen.clear();
        self.set_tm(None, None, cx);
        self.ai_sync_scan();
        self.load_drives(true, cx);
        self.touch(P_ALL, cx);
    }

    pub fn rescan(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.root_path.clone() else { return };
        if self.snap.shown.is_some() {
            // Its folder may not be there: keep what is known of it while looking (again). A refresh
            // that is being swapped in is fresh enough.
            if !self.snap.swapping {
                self.snap.retries = 0;
                drop_in_background(self.snap.refresh.replace(Scan::start(p, ScanOptions::default())));
                self.touch(P_TOOLBAR | P_STATUS, cx);
            }
            return;
        }
        self.open_root(p, false, cx);
    }

    pub fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: None });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.into_iter().next() {
                    let _ = this.update(cx, |this, cx| this.start_scan(p, cx));
                }
            }
        })
        .detach();
    }

    pub fn running(&self) -> bool {
        self.scan.is_some() && !self.progress.finished
    }

    /// The 100 ms timer. Notifies nothing unless something changed.
    fn tick(&mut self, cx: &mut Context<Self>) {
        let _slow = crate::perf::Slow::new("tick");
        self.ai_tick(cx);
        self.version_tick(cx);
        self.update_tick(cx);
        self.snap_tick(cx);
        self.start_tick(cx);
        let Some(scan) = &self.scan else { return };
        let p = scan.progress();
        crate::crash_mark::calm(p.finished && self.snap.refresh.is_none());
        let sig: Sig = (p.files, p.dirs, p.errors, p.finished);
        let flipped = p.finished != self.progress.finished;
        if flipped || (sig != self.status_sig || !p.finished) && self.status_at.elapsed() >= Duration::from_millis(250) {
            self.status_sig = sig;
            self.status_at = Instant::now();
            self.pulse = self.pulse.wrapping_add(1);
            self.progress = p;
            self.touch(if flipped { P_STATUS | P_TOOLBAR } else { P_STATUS }, cx);
            if flipped && self.progress.finished {
                self.scan_ended(cx);
            }
        }
        // A filtered rebuild walks the whole arena: refresh it less often.
        let every = if self.filter_text.is_empty() && !self.settings.findings_only { 300 } else { 1500 };
        if !self.hidden && sig != self.rows_sig && (flipped || self.rows_at.elapsed() >= Duration::from_millis(every)) {
            self.rows_sig = sig;
            self.request_rows(cx);
        }
        if !self.hidden && sig != self.tm_sig && (flipped || self.tm_at.elapsed() >= Duration::from_millis(500)) {
            self.tm_sig = sig;
            self.request_map(cx);
        }
        if self.pending_rescan && sig.3 {
            self.read_denied(cx);
        }
        if self.elev == Elev::Reading && sig.3 && self.elev_at.elapsed() >= Duration::from_secs(1) {
            self.elev = Elev::Done;
            self.touch(P_STATUS, cx);
        }
        // The tree was locked when the pointer came to this block of the map: its name is still missing.
        if let Some((_, at)) = self.hover.filter(|_| self.hover_path.is_empty()) {
            self.hover_at(Some(at), cx);
        }
        if self.need_fill {
            self.need_fill = false;
            self.touch(P_TABLE, cx);
        }
        if sig.3 && self.stats_sig != Some(sig) {
            self.stats_sig = Some(sig);
            self.check_missing(cx);
            self.refresh_stats(cx);
        }
    }

    /// Recompute "Top files" and "Extensions" on a background thread.
    pub fn refresh_stats(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &self.scan else { return };
        if self.stats_busy {
            self.stats_again = true;
            return;
        }
        self.stats_busy = true;
        let tree = scan.tree().clone();
        let epoch = self.scan_epoch;
        let task = cx.background_spawn(async move { crate::crash::guard(|| stats(&tree.read())) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let done = task.await;
            let _ = this.update(cx, |this, cx| {
                this.stats_busy = false;
                if std::mem::take(&mut this.stats_again) {
                    this.refresh_stats(cx);
                }
                let Some((top, exts)) = done.filter(|_| this.scan_epoch == epoch) else { return };
                this.top_files = top;
                this.exts = exts;
                if this.tab != Tab::Tree {
                    this.touch(P_TABLE, cx);
                }
            });
        })
        .detach();
    }
}

/// The largest files and the totals per extension.
pub(crate) type Stats = (Vec<(NodeId, u64, String)>, Vec<ExtStat>);

pub(crate) fn stats(t: &Tree) -> Stats {
    let root = t.root_path().to_path_buf();
    let top = t
        .largest_files(200)
        .into_iter()
        .map(|id| {
            let p = t.path(id);
            let rel = p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().into_owned();
            (id, t.get(id).size, rel)
        })
        .collect();
    (top, t.extension_stats())
}

impl HeftApp {
    /// Switch the interface language now ("" = the system's) and remember it.
    pub fn set_language(&mut self, code: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !heft_i18n::set_lang(code) {
            return;
        }
        self.settings.lang = code.to_string();
        self.settings.save();
        crate::i18n::component_locale();
        #[cfg(target_os = "macos")]
        crate::mac_menu::set(cx);
        self.filter.update(cx, |s, cx| s.set_placeholder(crate::i18n::t("search-placeholder"), window, cx));
        if std::env::var_os("HEFT_AI_DEMO").is_some() {
            self.ai_fill_demo(cx);
        }
        // Map labels and the chat's rows carry formatted text.
        self.request_map(cx);
        self.chat_sync(true, cx);
        self.touch(P_ALL, cx);
    }
}

/// Freeing the tree of a whole disk (hundreds of megabytes in chunks) is not for the UI thread.
pub(crate) fn drop_in_background(scan: Option<Scan>) {
    if let Some(scan) = scan {
        std::thread::spawn(move || drop(scan));
    }
}
