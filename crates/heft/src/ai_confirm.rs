//! Removal confirmations: the "Move to Trash…" of the Insights footer (every
//! path with its size and the total), the warning when a path holds the
//! running Heft itself, and the shared trash/delete flow behind every dialog.

use crate::ai_host::find_path;
use crate::ai_panel::size_text;
use crate::app::HeftApp;
use crate::i18n::{t, t_os};
use crate::theme::pal;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::*;
use gpui_kit::*;
use heft_core::{NodeId, platform};
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

/// Does `path` contain the running executable (or, on macOS, its .app bundle)?
pub fn holds_running_exe(path: &Path) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let norm = |p: &Path| -> Vec<String> {
        p.components()
            .filter(|c| !matches!(c, Component::RootDir | Component::CurDir))
            .map(|c| {
                let s = c.as_os_str().to_string_lossy().trim_start_matches(r"\\?\").to_string();
                if cfg!(windows) { s.to_lowercase() } else { s }
            })
            .collect()
    };
    let (exe, path) = (norm(&exe), norm(path));
    !path.is_empty() && exe.starts_with(&path)
}

/// Amber line for the dialogs, when removing `paths` would remove Heft itself.
pub fn exe_warning(paths: &[PathBuf], cx: &App) -> Option<Div> {
    paths.iter().any(|p| holds_running_exe(p)).then(|| {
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
            .child(t("remove-self-warning"))
    })
}

impl HeftApp {
    /// Trash (or delete) on a background thread, then drop every removed node from the tree.
    pub fn remove_paths(&mut self, items: Vec<(NodeId, PathBuf)>, permanent: bool, window: &mut Window, cx: &mut Context<Self>) {
        let epoch = self.scan_epoch;
        // Moving a big folder to the Recycle Bin takes a while: show at once that it is going.
        self.deleting.extend(items.iter().map(|i| i.0));
        self.touch(crate::app::P_TABLE, cx);
        let paths: Vec<PathBuf> = items.iter().map(|i| i.1.clone()).collect();
        let task = cx.background_spawn(async move {
            paths.iter().map(|p| if permanent { platform::delete_permanently(p) } else { platform::trash(p) }).collect::<Vec<_>>()
        });
        cx.spawn_in(window, async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
            let res = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let mut failed = None;
                for ((id, path), r) in items.into_iter().zip(res) {
                    this.deleting.remove(&id);
                    match r {
                        Ok(()) => this.remove_node(epoch, id, path, cx),
                        Err(e) => failed = Some(e),
                    }
                }
                this.touch(crate::app::P_TABLE, cx);
                if let Some(e) = failed {
                    window.push_notification(crate::i18n::tf("op-failed", &[("error", crate::i18n::Arg::Str(&e.to_string()))]), cx);
                }
            });
        })
        .detach();
    }

    /// Footer "Move to Trash…": every ticked card's paths, each with its size, and the total.
    pub fn ai_confirm_trash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let st = self.ai.st.clone();
        let mut paths: Vec<PathBuf> =
            st.suggestions.iter().filter(|s| self.ai.checked.contains(&s.id)).flat_map(|s| s.paths.iter().cloned()).collect();
        paths.sort();
        paths.dedup();
        // A path inside another selected one goes with it.
        let all: HashSet<PathBuf> = paths.iter().cloned().collect();
        paths.retain(|p| !p.ancestors().skip(1).any(|a| all.contains(a)));
        let marks = self.ai.marks.clone();
        let Some(items) = self.with_tree(|t| {
            paths
                .iter()
                .filter_map(|p| {
                    let id = marks.node_of.get(p).copied().filter(|id| (id.0 as usize) < t.len() && !t.is_removed(*id)).or_else(|| find_path(t, p))?;
                    (id != t.root()).then(|| (id, p.clone(), t.get(id).allocated))
                })
                .collect::<Vec<_>>()
        }) else {
            return;
        };
        if items.is_empty() {
            window.push_notification(t("remove-nothing"), cx);
            return;
        }
        let total: u64 = items.iter().map(|i| i.2).sum();
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let p = pal(cx);
            let mut list = v_flex().id("ai-confirm-list").max_h(px(260.)).overflow_y_scroll().gap(px(2.));
            for (_, path, size) in &items {
                list = list.child(
                    h_flex()
                        .gap_3()
                        .text_size(px(12.))
                        .child(div().flex_1().min_w_0().truncate().text_color(p.text2).child(path.display().to_string()))
                        .child(div().flex_none().child(size_text(*size))),
                );
            }
            let paths: Vec<PathBuf> = items.iter().map(|i| i.1.clone()).collect();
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
                        .child(div().flex_1().text_color(p.text2).child(crate::i18n::tf("remove-items", &[("n", items.len().into())])))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(size_text(total))),
                )
                .children(exe_warning(&paths, cx));
            let this = this.clone();
            let items: Vec<(NodeId, PathBuf)> = items.iter().map(|i| (i.0, i.1.clone())).collect();
            alert.title(t_os("remove-trash-title", "remove-trash-title-mac")).description(desc).width(px(560.)).confirm().ok_text(t_os("remove-trash-ok", "remove-trash-ok-mac")).cancel_text(t("cancel")).on_ok(
                move |_, window, cx| {
                    let items = items.clone();
                    let _ = this.update(cx, |this, cx| {
                        this.ai.checked.clear();
                        this.remove_paths(items, false, window, cx);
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
