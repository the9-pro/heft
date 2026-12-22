//! Removal confirmations: the "Move to Trash…" of the Insights footer (every
//! path with its size and the total), the one for a single item, and their
//! warnings. The removal itself is in `removal`.

use crate::ai_host::find_path;
use crate::ai_panel::size_text;
use crate::app::HeftApp;
use crate::i18n::{Arg, shown, t, t_os, tf};
use crate::removal::{bin_notice, in_bin, is_bin};
use crate::theme::pal;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::*;
use gpui_kit::*;
use heft_core::{NodeId, NodeKind, Tree};
use parking_lot::RwLock;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

/// A path as its parts, comparable: no `\\?\` prefix, one case on Windows.
fn parts(p: &Path) -> Vec<String> {
    p.components()
        .filter(|c| !matches!(c, Component::RootDir | Component::CurDir))
        .map(|c| {
            let s = c.as_os_str().to_string_lossy().trim_start_matches(r"\\?\").to_string();
            if cfg!(windows) { s.to_lowercase() } else { s }
        })
        .collect()
}

/// Does `path` contain the running executable (or, on macOS, its .app bundle)?
pub fn holds_running_exe(path: &Path) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let path = parts(path);
    !path.is_empty() && parts(&exe).starts_with(&path)
}

/// Amber line for the dialogs, when removing `paths` would remove Heft itself.
fn exe_warning(paths: &[PathBuf], cx: &App) -> Option<Div> {
    paths.iter().any(|p| holds_running_exe(p)).then(|| warning(t("remove-self-warning"), cx))
}

/// Amber lines for the dialogs, each warning once.
fn warnings(keys: &[&'static str], cx: &App) -> Vec<Div> {
    let mut seen = HashSet::new();
    keys.iter().filter(|k| seen.insert(**k)).map(|k| warning(t(k), cx)).collect()
}

fn warning(text: &'static str, cx: &App) -> Div {
    let p = pal(cx);
    h_flex()
        .gap_2()
        .px(px(8.))
        .py(px(6.))
        .rounded(px(6.))
        .bg(p.warn_bg)
        .text_color(p.warn)
        .text_size(px(12.))
        .child(Icon::new(gpui_kit::assets::IconName::TriangleAlert).size_3p5().flex_none())
        .child(div().flex_1().min_w_0().child(text))
}

/// Folders of the system, the installed programs and the people; the second list with all that is in them.
fn system_folders() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let env = |names: &[&str]| -> Vec<PathBuf> { names.iter().filter_map(std::env::var_os).map(PathBuf::from).collect() };
    if cfg!(windows) {
        let mut own = env(&["ProgramFiles", "ProgramFiles(x86)", "ProgramData", "USERPROFILE", "APPDATA", "LOCALAPPDATA"]);
        // C:\Users
        own.extend(env(&["PUBLIC"]).iter().filter_map(|p| p.parent().map(PathBuf::from)));
        (own, env(&["SystemRoot"]))
    } else {
        let mut own: Vec<PathBuf> = ["/Applications", "/Library", "/Users", "/private", "/usr", "/opt", "/etc", "/var"].map(PathBuf::from).into();
        for home in env(&["HOME"]) {
            own.push(home.join("Library"));
            own.push(home);
        }
        (own, ["/System", "/bin", "/sbin", "/usr/bin", "/usr/lib", "/usr/sbin"].map(PathBuf::from).into())
    }
}

/// What to warn about before `id` (at `path`) is removed. Off the UI thread.
fn caution(tree: &Tree, id: NodeId, path: &Path) -> Option<&'static str> {
    let (own, whole) = system_folders();
    let at = parts(path);
    if own.iter().chain(&whole).any(|p| parts(p).starts_with(&at)) {
        return Some("remove-warn-system");
    }
    // A folder the rules know says it better than where it is.
    heft_ai::caution(tree, id).unwrap_or_else(|| whole.iter().any(|p| at.starts_with(&parts(p))).then_some("remove-warn-system"))
}

/// One item of a confirmation.
#[derive(Clone)]
struct Item {
    path: PathBuf,
    size: u64,
    files: u64,
    is_dir: bool,
    warn: Option<&'static str>,
    /// Behind it is another disk or a system folder: not to be removed from here.
    other_disk: bool,
    /// Some of the files are also used from other folders (hard links).
    shared: bool,
    /// With it goes the last copy of something flagged as an extra copy.
    last_copy: bool,
    /// The folder holds more than was counted: listed only in part, or without access.
    partial: bool,
}

/// Is something in `id` not counted? Walks what is in it.
fn partial(t: &Tree, id: NodeId) -> bool {
    if !t.is_complete(id) {
        return true;
    }
    let mut dirs = vec![id];
    while let Some(d) = dirs.pop() {
        if t.get(d).flags.error {
            return true;
        }
        dirs.extend(t.children_iter(d).filter(|&c| t.get(c).kind == NodeKind::Dir));
    }
    false
}

fn amount(size: u64, partial: bool) -> String {
    let size = size_text(size);
    if partial { tf("remove-at-least", &[("size", Arg::Str(&size))]) } else { size }
}

/// `path` in the tree, ready for a confirmation; `None` when it is not there or is the root.
fn item(t: &Tree, path: &Path) -> Option<Item> {
    let id = find_path(t, path).filter(|id| *id != t.root())?;
    let (n, path) = (t.get(id), t.path(id));
    let (is_dir, warn) = (n.kind == NodeKind::Dir, caution(t, id, &path));
    Some(Item {
        size: n.allocated,
        files: n.files,
        is_dir,
        warn,
        other_disk: crate::menu::other_disk(t, id),
        shared: n.flags.shared,
        last_copy: false,
        partial: is_dir && partial(t, id),
        path,
    })
}

impl HeftApp {
    pub fn confirm_remove(&mut self, id: NodeId, permanent: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.with_path(id, window, cx, move |this, path, window, cx| this.confirm_remove_path(path, permanent, window, cx));
    }

    /// Ask for confirmation, then trash or delete. What the dialog tells is read from the tree in
    /// the background.
    pub fn confirm_remove_path(&mut self, path: PathBuf, permanent: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.root_path.as_ref() == Some(&path) || self.removal.holds(&path) {
            return;
        }
        // What is in the bin cannot go there once more, and the bin itself is emptied, not deleted.
        if in_bin(&path) && (!permanent || is_bin(&path)) {
            window.push_notification(bin_notice(t_os("remove-bin-refuse", "remove-bin-refuse-mac").to_string()), cx);
            return;
        }
        self.ask_after(
            window,
            cx,
            move |tree| item(&tree.read(), &path).into_iter().collect(),
            move |this, mut items, window, cx| {
                if let Some(item) = items.pop() {
                    this.ask_remove(item, permanent, window, cx);
                }
            },
        );
    }

    /// Read the items of a confirmation in the background, one confirmation at a time.
    fn ask_after(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        read: impl FnOnce(&RwLock<Tree>) -> Vec<Item> + Send + 'static,
        ask: impl FnOnce(&mut Self, Vec<Item>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(scan) = self.scan.as_ref().filter(|_| !self.removal.asking) else { return };
        self.removal.asking = true;
        let (tree, root) = (scan.tree().clone(), self.root_path.clone());
        let task = cx.background_spawn(async move { crate::crash::guard(|| read(&tree)).unwrap_or_default() });
        cx.spawn_in(window, async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
            let mut items = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.removal.asking = false;
                if this.root_path != root {
                    return;
                }
                let all = items.len();
                items.retain(|i| !i.other_disk);
                if items.len() < all {
                    window.push_notification(t("remove-other-disk"), cx);
                }
                if all == 0 {
                    window.push_notification(t("remove-nothing"), cx);
                } else if !items.is_empty() {
                    ask(this, items, window, cx);
                }
            });
        })
        .detach();
    }

    fn ask_remove(&mut self, item: Item, permanent: bool, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        let title = if permanent { t("remove-delete-title") } else { t_os("remove-trash-title", "remove-trash-title-mac") };
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let size = amount(item.size, item.partial);
            let what = if item.is_dir && !item.partial { tf("remove-size-folder", &[("size", Arg::Str(&size)), ("n", item.files.into())]) } else { size };
            let desc = v_flex()
                .gap(px(10.))
                .child(shown(&item.path.display().to_string()).into_owned())
                .child(div().text_color(pal(cx).text2).child(what))
                .children(permanent.then(|| t("remove-cannot-undo")))
                .children(item.partial.then(|| warning(t("remove-uncounted-warning"), cx)))
                .children(warnings(item.warn.as_slice(), cx))
                .children(item.shared.then(|| t("remove-shared-note")))
                .children(exe_warning(std::slice::from_ref(&item.path), cx));
            let ok = if permanent { t("remove-delete-ok") } else { t_os("remove-trash-ok", "remove-trash-ok-mac") };
            let (this, path, size) = (this.clone(), item.path.clone(), item.size);
            alert.title(title).description(desc).confirm().ok_text(ok).cancel_text(t("cancel")).on_ok(move |_, _, cx| {
                let _ = this.update(cx, |this, cx| this.remove_paths(vec![(path.clone(), size)], permanent, cx));
                true
            })
        });
    }

    /// Footer "Move to Trash…": every ticked card's paths, each with its size, and the total.
    pub fn ai_confirm_trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let st = self.ai.st.clone();
        let ticked: Vec<_> = st.suggestions.iter().filter(|s| self.ai.checked.contains(&s.id) && !s.dismissed && s.verdict != heft_ai::Verdict::Keep).collect();
        let mut paths: Vec<PathBuf> = ticked.iter().flat_map(|s| &s.paths).filter(|p| !in_bin(p) && !self.removal.holds(p)).cloned().collect();
        let copies: Vec<PathBuf> = ticked.iter().filter(|s| s.category == "duplicate").flat_map(|s| s.paths.iter().cloned()).collect();
        // Still in the tree, but not to be counted as a copy that stays.
        let leaving: Vec<PathBuf> = self.removal.paths.iter().cloned().collect();
        self.ask_after(
            window,
            cx,
            move |tree| {
                paths.sort();
                paths.dedup();
                // A path inside another selected one goes with it.
                let all: HashSet<PathBuf> = paths.iter().cloned().collect();
                paths.retain(|p| !p.ancestors().skip(1).any(|a| all.contains(a)));
                // A card says that one copy stays, but another ticked card may take that one.
                let going = [paths.as_slice(), &leaving].concat();
                let last = heft_ai::last_copies(tree, &going, &copies);
                let last: HashSet<&Path> = last.iter().flat_map(|p| p.ancestors()).collect();
                let t = tree.read();
                let warned = |p: &PathBuf| item(&t, p).map(|i| Item { last_copy: last.contains(p.as_path()), ..i });
                paths.iter().filter_map(warned).collect()
            },
            |this, items, window, cx| this.ask_trash(items, window, cx),
        );
    }

    fn ask_trash(&mut self, items: Vec<Item>, window: &mut Window, cx: &mut Context<Self>) {
        let total: u64 = items.iter().map(|i| i.size).sum();
        let shared = items.iter().any(|i| i.shared);
        let partial = items.iter().any(|i| i.partial);
        let last_copy = items.iter().any(|i| i.last_copy).then_some("remove-last-copy-warning");
        let uncounted = partial.then_some("remove-uncounted-warning");
        let warn: Vec<&'static str> = items.iter().filter_map(|i| i.warn).chain(last_copy).chain(uncounted).collect();
        let paths: Vec<PathBuf> = items.iter().map(|i| i.path.clone()).collect();
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let p = pal(cx);
            let mut list = v_flex().id("ai-confirm-list").max_h(px(260.)).overflow_y_scroll().gap(px(4.));
            for i in &items {
                let color = if i.warn.is_some() || i.last_copy { p.warn } else { p.text2 };
                list = list.child(
                    h_flex()
                        .items_start()
                        .gap_3()
                        .text_size(px(12.))
                        // Whole, on several lines if need be: the end tells what goes.
                        .child(div().flex_1().min_w_0().text_color(color).child(shown(&i.path.display().to_string()).into_owned()))
                        .child(div().flex_none().child(amount(i.size, i.partial))),
                );
            }
            let desc = v_flex()
                .gap(px(10.))
                .font_features(crate::theme::tabular())
                .child(list)
                .child(
                    h_flex()
                        .pt(px(6.))
                        .border_t_1()
                        .border_color(p.divider)
                        .text_size(px(12.))
                        .child(div().flex_1().text_color(p.text2).child(tf("remove-items", &[("n", items.len().into())])))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(amount(total, partial))),
                )
                .children(warnings(&warn, cx))
                .children(shared.then(|| div().text_size(px(12.)).text_color(p.text2).child(t("remove-shared-note"))))
                .children(exe_warning(&paths, cx));
            let this = this.clone();
            let items: Vec<(PathBuf, u64)> = items.iter().map(|i| (i.path.clone(), i.size)).collect();
            alert.title(t_os("remove-trash-title", "remove-trash-title-mac")).description(desc).width(px(560.)).confirm().ok_text(t_os("remove-trash-ok", "remove-trash-ok-mac")).cancel_text(t("cancel")).on_ok(
                move |_, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.ai.checked.clear();
                        this.remove_paths(items.clone(), false, cx);
                    });
                    true
                },
            )
        });
    }

    /// Dev switch HEFT_AI_VIEW=confirm: tick the safe findings and open the removal dialog once they are in.
    pub fn ai_dev_confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.ai.dev_confirm || self.ai.marks.by_sugg.is_empty() {
            return;
        }
        self.ai.dev_confirm = false;
        let me = cx.entity().downgrade();
        window.defer(cx, move |window, cx| {
            let _ = me.update(cx, |this, cx| {
                let ids: Vec<u64> = this.ai.st.suggestions.iter().filter(|s| s.verdict == heft_ai::Verdict::Safe).map(|s| s.id).collect();
                this.ai.checked.extend(ids);
                this.touch(crate::app::P_AI, cx);
                this.ai_confirm_trash(window, cx);
            });
        });
    }
}
