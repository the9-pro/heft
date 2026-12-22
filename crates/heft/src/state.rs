//! View settings (mode, unit, sorting, columns) and their tiny persisted file.

use crate::rows::Totals;
use heft_core::fmt::Unit;
use heft_core::{NodeInfo, SortKey};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Mode {
    Size,
    Allocated,
    Files,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Size, Mode::Allocated, Mode::Files];
    pub fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Mode::Size => "mode-size",
            Mode::Allocated => "mode-allocated",
            Mode::Files => "mode-files",
        })
    }
    /// The metric this mode measures shares with, of a node's totals.
    pub fn pick(self, t: Totals) -> u64 {
        match self {
            Mode::Size => t.size,
            Mode::Allocated => t.allocated,
            Mode::Files => t.files,
        }
    }
    pub fn metric(self, n: &NodeInfo) -> u64 {
        self.pick(Totals { size: n.size, allocated: n.allocated, files: n.files })
    }
    /// Order of the table by that metric.
    pub fn sort_key(self) -> SortKey {
        match self {
            Mode::Size => SortKey::Size,
            Mode::Allocated => SortKey::Allocated,
            Mode::Files => SortKey::Files,
        }
    }
}

/// Unit choices and their catalog keys.
pub const UNITS: [(Unit, &str); 4] = [(Unit::Auto, "unit-auto"), (Unit::GB, "unit-gb"), (Unit::MB, "unit-mb"), (Unit::KB, "unit-kb")];

/// Table columns after Name. Name is flexible; these have resizable widths.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Col {
    Size,
    Allocated,
    Files,
    Folders,
    Percent,
    Modified,
}

impl Col {
    pub const ALL: [Col; 6] = [Col::Size, Col::Allocated, Col::Files, Col::Folders, Col::Percent, Col::Modified];
    pub fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Col::Size => "col-size",
            Col::Allocated => "col-allocated",
            Col::Files => "col-files",
            Col::Folders => "col-folders",
            Col::Percent => "col-percent",
            Col::Modified => "col-modified",
        })
    }
    /// What a click on the header sorts by; shares follow the mode.
    pub fn sort_key(self, mode: Mode) -> SortKey {
        match self {
            Col::Percent => mode.sort_key(),
            Col::Size => SortKey::Size,
            Col::Allocated => SortKey::Allocated,
            Col::Files => SortKey::Files,
            Col::Folders => SortKey::Dirs,
            Col::Modified => SortKey::Modified,
        }
    }
    pub fn default_width(self) -> f32 {
        match self {
            Col::Size | Col::Allocated => 96.,
            Col::Files | Col::Folders => 84.,
            Col::Percent => 150.,
            Col::Modified => 104.,
        }
    }
}

/// Names of the sort keys in the settings file.
const SORTS: [(SortKey, &str); 6] = [
    (SortKey::Name, "name"),
    (SortKey::Size, "size"),
    (SortKey::Allocated, "allocated"),
    (SortKey::Files, "files"),
    (SortKey::Dirs, "folders"),
    (SortKey::Modified, "modified"),
];

#[derive(Clone, Debug)]
pub struct Settings {
    pub mode: Mode,
    pub unit: Unit,
    pub show_files: bool,
    pub treemap: bool,
    pub treemap_height: f32,
    pub sort: SortKey,
    pub descending: bool,
    pub widths: [f32; 6],
    /// Size of the window when it is not maximized, whether it is, and the display it was on.
    pub window: (f32, f32),
    pub maximized: bool,
    pub display: String,
    /// Last scanned folders, newest first.
    pub recent: Vec<String>,
    /// Assistant: Insights panel shown, its width, map spotlight, tree filter.
    pub ai_panel: bool,
    pub ai_width: f32,
    pub spotlight: bool,
    pub findings_only: bool,
    /// Updates: check by itself, when it last did (unix seconds), the release whose dot was dismissed.
    pub update_auto: bool,
    pub update_checked: u64,
    pub update_skip: String,
    /// Interface language code; empty: the system's.
    pub lang: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::Size,
            unit: Unit::Auto,
            show_files: true,
            treemap: true,
            treemap_height: 300.,
            sort: SortKey::Size,
            descending: true,
            widths: Col::ALL.map(Col::default_width),
            window: (1280., 820.),
            maximized: false,
            display: String::new(),
            recent: Vec::new(),
            ai_panel: false,
            ai_width: 380.,
            spotlight: false,
            findings_only: false,
            update_auto: true,
            update_checked: 0,
            update_skip: String::new(),
            lang: String::new(),
        }
    }
}

impl Settings {
    pub fn push_recent(&mut self, path: &std::path::Path) {
        let p = path.to_string_lossy().into_owned();
        self.recent.retain(|r| *r != p);
        self.recent.insert(0, p);
        self.recent.truncate(6);
    }

    /// `%APPDATA%\heft\settings.txt`; under HEFT_DATA_DIR (a test profile) inside it.
    fn path() -> Option<PathBuf> {
        if let Some(d) = std::env::var_os("HEFT_DATA_DIR") {
            return Some(PathBuf::from(d).join("settings.txt"));
        }
        let base = if cfg!(windows) {
            std::env::var_os("APPDATA").map(PathBuf::from)
        } else {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
        }?;
        Some(base.join("heft").join("settings.txt"))
    }

    pub fn load() -> Settings {
        let mut s = Settings::default();
        let Some(text) = Settings::path().and_then(|p| crate::settings_file::read(&p).ok()) else {
            // Another window may have the file by the first save: only changes to the defaults go into it.
            crate::settings_file::loaded(s.text());
            return s;
        };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            if k == "recent" {
                s.recent.push(v.to_string());
                continue;
            }
            let f = v.parse::<f32>().ok().filter(|f| f.is_finite()).unwrap_or(0.);
            match k {
                "mode" => s.mode = *Mode::ALL.get(f as usize).unwrap_or(&Mode::Size),
                "unit" => s.unit = UNITS.get(f as usize).map_or(Unit::Auto, |u| u.0),
                "show_files" => s.show_files = v == "1",
                "treemap" => s.treemap = v == "1",
                "treemap_height" if f >= 80. => s.treemap_height = f,
                "win_w" if f >= 400. => s.window.0 = f,
                "win_h" if f >= 300. => s.window.1 = f,
                "win_max" => s.maximized = v == "1",
                "win_display" => s.display = v.to_string(),
                "sort" => {
                    if let Some(k) = SORTS.iter().find(|x| x.1 == v) {
                        s.sort = k.0;
                    }
                }
                "descending" => s.descending = v != "0",
                "ai_panel" => s.ai_panel = v == "1",
                "ai_width" if f >= 280. => s.ai_width = f,
                "spotlight" => s.spotlight = v == "1",
                "update_auto" => s.update_auto = v != "0",
                "update_checked" => s.update_checked = v.parse().unwrap_or(0),
                "update_skip" => s.update_skip = v.to_string(),
                "lang" => s.lang = v.trim().to_string(),
                _ => {
                    if let Some(i) = k.strip_prefix("col").and_then(|i| i.parse::<usize>().ok()) {
                        if i < 6 && f >= 30. {
                            s.widths[i] = f;
                        }
                    }
                }
            }
        }
        crate::settings_file::loaded(s.text());
        s
    }

    fn text(&self) -> String {
        let mode = Mode::ALL.iter().position(|m| *m == self.mode).unwrap_or(0);
        let unit = UNITS.iter().position(|u| u.0 == self.unit).unwrap_or(0);
        let mut out = format!(
            "mode={mode}\nunit={unit}\nshow_files={}\ntreemap={}\ntreemap_height={}\nwin_w={}\nwin_h={}\n",
            self.show_files as u8, self.treemap as u8, self.treemap_height, self.window.0, self.window.1
        );
        let sort = SORTS.iter().find(|x| x.0 == self.sort).map_or("size", |x| x.1);
        out.push_str(&format!("win_max={}\nwin_display={}\nsort={sort}\ndescending={}\n", self.maximized as u8, self.display, self.descending as u8));
        out.push_str(&format!("ai_panel={}\nai_width={}\nspotlight={}\n", self.ai_panel as u8, self.ai_width, self.spotlight as u8));
        out.push_str(&format!("update_auto={}\nupdate_checked={}\nupdate_skip={}\nlang={}\n", self.update_auto as u8, self.update_checked, self.update_skip, self.lang));
        for (i, w) in self.widths.iter().enumerate() {
            out.push_str(&format!("col{i}={w}\n"));
        }
        for r in &self.recent {
            out.push_str(&format!("recent={r}\n"));
        }
        out
    }

    pub fn save(&self) {
        let Some(path) = Settings::path() else { return };
        let out = self.text();
        // Written on a thread: while a scan keeps the disk busy a small write can take a second.
        static LATEST: AtomicU64 = AtomicU64::new(0);
        static WRITING: Mutex<()> = Mutex::new(());
        let seq = LATEST.fetch_add(1, Ordering::SeqCst) + 1;
        let pending = crate::snapshot::pending();
        std::thread::spawn(move || {
            let _pending = pending;
            let _guard = WRITING.lock();
            if LATEST.load(Ordering::SeqCst) != seq {
                return;
            }
            crate::settings_file::write(&path, out);
        });
    }
}

pub fn share(part: u64, whole: u64) -> f32 {
    if whole == 0 { 0. } else { (part as f64 / whole as f64) as f32 }
}
