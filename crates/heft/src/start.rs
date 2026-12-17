//! Start screen: volume cards with usage bars, recent folders, folder picker.

use crate::app::HeftApp;
use crate::i18n::t;
use crate::state::share;
use crate::theme::{card, pal, tabular};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::*;
use gpui_kit::*;

use heft_core::platform::{self, Volume};
use std::path::PathBuf;

/// Volumes from the core, with a local fallback while the core returns none.
pub fn list_volumes() -> Vec<Volume> {
    let v = platform::volumes();
    if !v.is_empty() {
        return v;
    }
    let mut mounts: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    for letter in b'A'..=b'Z' {
        let p = PathBuf::from(format!("{}:\\", letter as char));
        if p.exists() {
            mounts.push(p);
        }
    }
    #[cfg(not(windows))]
    {
        mounts.push(PathBuf::from("/"));
        if let Ok(rd) = std::fs::read_dir("/Volumes") {
            mounts.extend(rd.flatten().map(|e| e.path()).filter(|p| !p.is_symlink()));
        }
    }
    mounts
        .into_iter()
        .map(|m| {
            let (total, free) = platform::disk_space(&m).unwrap_or((0, 0));
            Volume { name: m.to_string_lossy().into_owned(), mount_point: m, file_system: String::new(), total, free, removable: false }
        })
        .collect()
}

impl HeftApp {
    pub fn render_start(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let (accent, hover) = (p.accent, p.hover);
        let cards = self.volumes.iter().enumerate().map(|(i, v)| {
            let used = v.total.saturating_sub(v.free);
            let frac = share(used, v.total);
            let mount = v.mount_point.clone();
            let bar_color = if frac > 0.9 { p.danger } else { p.accent.opacity(0.85) };
            let mount_text = v.mount_point.display().to_string();
            let sub = if v.file_system.is_empty() || v.name == mount_text {
                v.file_system.clone()
            } else {
                format!("{}  ·  {}", mount_text.trim_end_matches('\\'), v.file_system)
            };
            card(&p)
                .id(("vol", i))
                .w(px(264.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(14.))
                .cursor_pointer()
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
                                .child(div().font_weight(FontWeight::SEMIBOLD).truncate().child(v.name.clone()))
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
                .child(div().text_size(px(12.)).text_color(p.text2).child(crate::statusbar::free_of(v.free, v.total)))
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
                .child(div().truncate().text_color(p.text2).child(path.clone()))
                .on_click(cx.listener(move |this, _, _, cx| this.start_scan(target.clone(), cx)))
        });
        let has_recent = !self.settings.recent.is_empty();
        let heading = |text: &'static str| div().text_size(px(12.)).text_color(p.text3).child(t(text));
        let control = p.control;
        v_flex().flex_1().min_h_0().items_center().justify_center().font_features(tabular()).child(
            v_flex()
                .w_full()
                .max_w(px(840.))
                .gap(px(14.))
                .p(px(24.))
                .child(
                    h_flex()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .child(div().text_size(px(22.)).font_weight(FontWeight::SEMIBOLD).child(t("start-title")))
                                .child(div().text_color(p.text2).child(t("start-subtitle"))),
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
