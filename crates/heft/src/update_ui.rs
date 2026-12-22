//! Updates in the window: the check in the background at start and every few
//! hours, the dot on the version when a newer release is out, and the
//! "About and updates" page opened by a click on the version. Network, disk
//! and signature checks run in background tasks; the UI thread only swaps
//! results in. After an install the restart is `HeftApp::restart`, the same
//! as for a copy replaced by tools\install.ps1.

use crate::app::{HeftApp, P_ROOT};
use crate::i18n::{Arg, size_auto, t, tf};
use crate::theme::{Pal, pal};
use crate::update::{self, Manifest};
use crate::update_install::{self as install, NoInstall};
use crate::version::Restart;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::text::{TextView, TextViewState};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const FIRST: Duration = Duration::from_secs(5);
const EVERY: Duration = Duration::from_secs(6 * 3600);
/// Checks that keep failing this long (seconds) are said on the About page.
const FAILING: u64 = 7 * 24 * 3600;
const LOGO: &[u8] = include_bytes!("../../../assets/brand/icon-1024.png");

#[derive(Clone, Default, PartialEq)]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    Downloading,
    /// The new version is in place; a restart runs it.
    Installed,
    Failed(String),
}

#[derive(Default)]
pub struct UpdUi {
    pub open: bool,
    pub phase: Phase,
    /// The newer release, its signature checked.
    pub latest: Option<Arc<Manifest>>,
    notes: Option<Entity<TextViewState>>,
    /// Whether this copy can replace itself; `None` until known.
    can_install: Option<Result<(), NoInstall>>,
    done: Arc<AtomicU64>,
    /// The answer to "Check now": up to date, or why the check failed.
    told: Option<String>,
    /// Why the last check failed.
    check_error: Option<String>,
    next: Option<Instant>,
    logo: Option<Arc<Image>>,
    /// "Connect to your AI agent" just copied its text (mcp_ui); `mcp_seq` tells the latest click.
    pub mcp_copied: bool,
    pub mcp_seq: u64,
}

impl HeftApp {
    /// A newer version that was not skipped: the dot on the version.
    pub fn update_dot(&self) -> bool {
        self.upd.phase != Phase::Installed && self.upd.latest.as_ref().is_some_and(|m| m.version != self.settings.update_skip)
    }

    /// Part of the 100 ms timer.
    pub fn update_tick(&mut self, cx: &mut Context<Self>) {
        let Some(next) = self.upd.next else {
            self.upd.next = Some(Instant::now() + FIRST);
            let task = cx.background_spawn(async move {
                install::clean_old();
                install::installable()
            });
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let can = task.await;
                eprintln!("[update] v{} on {}: install {:?}", crate::version::SEMVER, update::platform_key(), can);
                let _ = this.update(cx, |this, _| this.upd.can_install = Some(can));
            })
            .detach();
            return;
        };
        if self.upd.phase == Phase::Downloading && self.upd.open {
            self.touch(P_ROOT, cx);
        }
        if Instant::now() >= next {
            self.upd.next = Some(Instant::now() + EVERY);
            if self.settings.update_auto {
                self.update_check(false, cx);
            }
        }
    }

    /// Ask for the manifest in the background. `by_hand`: say what came of it.
    pub fn update_check(&mut self, by_hand: bool, cx: &mut Context<Self>) {
        if matches!(self.upd.phase, Phase::Checking | Phase::Downloading | Phase::Installed) {
            return;
        }
        self.upd.phase = Phase::Checking;
        self.upd.told = None;
        self.touch(P_ROOT, cx);
        let task = cx.background_spawn(async move { crate::crash::guard(update::check).unwrap_or_else(|| Err("internal error".into())) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = task.await;
            let _ = this.update(cx, |this, cx| this.update_checked(r, by_hand, cx));
        })
        .detach();
    }

    fn update_checked(&mut self, r: Result<Option<Manifest>, String>, by_hand: bool, cx: &mut Context<Self>) {
        self.upd.phase = Phase::Idle;
        self.upd.check_error = r.as_ref().err().cloned();
        match r {
            Ok(m) => {
                eprintln!("[update] checked: {}", m.as_ref().map_or("nothing newer".to_string(), |m| format!("{} is out", m.version)));
                self.settings.update_checked = crate::snapshot::now();
                self.settings.save();
                let changed = self.upd.latest.as_ref().map(|l| &l.version) != m.as_ref().map(|m| &m.version);
                if changed {
                    self.upd.notes = m.as_ref().filter(|m| !m.notes.trim().is_empty()).map(|m| {
                        let src = m.notes.clone();
                        cx.new(|cx| TextViewState::markdown(&src, cx).selectable(true))
                    });
                    self.upd.latest = m.map(Arc::new);
                }
                if by_hand && self.upd.latest.is_none() {
                    self.upd.told = Some(t("upd-up-to-date").to_string());
                }
            }
            // Offline or GitHub unreachable: silent unless asked, or it goes on for days (render_update_state).
            Err(e) => {
                eprintln!("[update] check failed: {e}");
                if by_hand {
                    self.upd.told = Some(tf("upd-check-failed", &[("error", Arg::Str(&e))]));
                }
            }
        }
        self.touch(P_ROOT, cx);
    }

    /// Download, verify and install the newer version, in the background.
    pub fn update_install(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.upd.latest.clone() else { return };
        // Another window or an installer already put a newer copy in place: a restart is all that is left.
        if self.ver.ready {
            return;
        }
        if !matches!(self.upd.phase, Phase::Idle | Phase::Failed(_)) || self.upd.can_install != Some(Ok(())) || m.asset().is_none() {
            return;
        }
        self.upd.phase = Phase::Downloading;
        self.upd.done.store(0, Ordering::Relaxed);
        let done = self.upd.done.clone();
        let task = cx.background_spawn(async move { crate::crash::guard(|| install::install(&m, &done)).unwrap_or_else(|| Err("internal error".into())) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = task.await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(ours) => {
                        eprintln!("[update] {}", if ours { "installed" } else { "a newer copy is already in place" });
                        this.upd.phase = if ours { Phase::Installed } else { Phase::Idle };
                        this.ver.ready = true;
                    }
                    Err(e) => {
                        eprintln!("[update] install failed: {e}");
                        this.upd.phase = Phase::Failed(e);
                    }
                }
                this.touch(P_ROOT, cx);
            });
        })
        .detach();
        self.touch(P_ROOT, cx);
    }

    pub fn toggle_about(&mut self, cx: &mut Context<Self>) {
        self.upd.open = !self.upd.open;
        self.touch(P_ROOT, cx);
    }

    /// The "About and updates" page, over the window under the title bar.
    pub fn render_about(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.upd.open {
            return None;
        }
        let p = pal(cx);
        let logo = self.upd.logo.get_or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Png, LOGO.to_vec()))).clone();
        let hover = p.hover;
        let link = |id: &'static str, text: &'static str, url: &'static str| {
            div().id(id).text_color(p.accent).cursor_pointer().child(text).on_click(move |_, _, cx| cx.open_url(url))
        };
        let head = h_flex()
            .gap(px(14.))
            .items_center()
            .child(img(logo).size(px(52.)).rounded(px(10.)).flex_none())
            .child(
                v_flex()
                    .flex_1()
                    .gap(px(2.))
                    .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).child("The9Pro Heft"))
                    .child(div().text_size(px(12.)).text_color(p.text2).child(format!(
                        "{} · {}",
                        crate::version::label(),
                        if crate::version::RELEASE { t("upd-stable") } else { t("upd-dev-build") }
                    )))
                    .child(
                        h_flex()
                            .gap_3()
                            .text_size(px(12.))
                            .child(link("about-site", "heft.the9.pro", "https://heft.the9.pro"))
                            .child(link("about-gh", "GitHub", "https://github.com/the9-pro/heft")),
                    ),
            )
            .child(
                div()
                    .id("about-close")
                    .size(px(26.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(Icon::new(Ico::X).size_4().text_color(p.text2))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_about(cx))),
            );
        let card = v_flex()
            .id("about")
            .absolute()
            .top(px(40.))
            .left(px(12.))
            .w(px(500.))
            .max_h(px((self.win_size.1 - 90.).max(200.)))
            .overflow_y_scroll()
            .p(px(16.))
            .gap(px(12.))
            .rounded(px(10.))
            .bg(if p.dark { rgb(0x2a2d33) } else { rgb(0xffffff) })
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .occlude()
            .child(head)
            .child(div().h(px(1.)).w_full().bg(p.border))
            .child(self.render_update_state(&p, cx))
            .children(self.render_release_notes(&p, cx))
            .child(div().h(px(1.)).w_full().bg(p.border))
            .child(self.render_update_options(&p, cx))
            .child(div().h(px(1.)).w_full().bg(p.border))
            .child(self.render_language(&p, cx))
            .child(div().h(px(1.)).w_full().bg(p.border))
            .child(self.render_mcp_connect(&p, cx))
            .child(div().text_size(px(11.)).text_color(p.text3).child(tf("upd-build", &[("build", Arg::Str(&crate::version::build()))])));
        let backdrop = div()
            .id("about-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.toggle_about(cx)));
        Some(div().absolute().top_0().left_0().size_full().child(backdrop).child(card).into_any_element())
    }

    /// The status line of the page and its main button.
    fn render_update_state(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let row = |title: String, sub: String| {
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(title))
                .child(div().text_size(px(12.)).text_color(p.text2).child(sub))
        };
        let kind = if crate::version::RELEASE { t("upd-stable") } else { t("upd-dev-build") };
        let current = tf("upd-current", &[("version", Arg::Str(crate::version::SEMVER)), ("kind", Arg::Str(kind))]);
        let mut el = h_flex().gap_3().items_center();
        if self.ver.ready && self.upd.phase != Phase::Downloading {
            let title = match (&self.upd.phase, &self.upd.latest) {
                (Phase::Installed, Some(m)) => tf("upd-installed", &[("version", Arg::Str(&m.version))]),
                _ => t("upd-replaced").to_string(),
            };
            let page = self.upd.latest.as_ref().map_or(update::RELEASES_PAGE, |m| m.page()).to_string();
            let waiting = self.removal.waits(crate::removal::Then::Restart);
            let (sub, failed) = match &self.ver.restart {
                Restart::Failed(e) => (tf("version-restart-failed", &[("error", Arg::Str(e))]), true),
                _ if waiting => (t("version-restart-waiting").to_string(), false),
                _ => (t("upd-restart-hint").to_string(), false),
            };
            return el
                .child(row(title, sub))
                .child(
                    Button::new("upd-restart")
                        .small()
                        .primary()
                        .label(t("upd-restart"))
                        .loading(waiting || self.ver.restart == Restart::Going)
                        .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                )
                .when(failed, |el| {
                    el.child(Button::new("upd-page").small().ghost().label(t("upd-release-page")).on_click(move |_, _, cx| cx.open_url(&page)))
                });
        }
        let Some(m) = self.upd.latest.clone() else {
            let checking = self.upd.phase == Phase::Checking;
            let at = self.settings.update_checked;
            let ago = || crate::ai_chat_sheets::ago(Some(at as f64 * 1000.));
            let failing = self.upd.check_error.as_ref().filter(|_| !checking && (self.upd.told.is_some() || crate::snapshot::now().saturating_sub(at) > FAILING));
            let sub = match (&self.upd.told, failing) {
                _ if checking => t("upd-checking").to_string(),
                (Some(told), _) => told.clone(),
                (None, Some(e)) if at == 0 => tf("upd-check-failed", &[("error", Arg::Str(e))]),
                (None, Some(e)) => tf("upd-check-failing", &[("ago", Arg::Str(&ago())), ("error", Arg::Str(e))]),
                (None, None) if at == 0 => t("upd-not-checked").to_string(),
                (None, None) => tf("upd-last-checked", &[("ago", Arg::Str(&ago()))]),
            };
            let page = failing.map(|_| {
                Button::new("upd-page").small().ghost().label(t("upd-release-page")).on_click(|_, _, cx| cx.open_url(update::RELEASES_PAGE))
            });
            return el.child(row(current, sub)).children(page).child(
                Button::new("upd-check")
                    .small()
                    .label(t("upd-check-now"))
                    .loading(checking)
                    .on_click(cx.listener(|this, _, _, cx| this.update_check(true, cx))),
            );
        };
        let page = m.page().to_string();
        let open_page = move |_: &ClickEvent, _: &mut Window, cx: &mut App| cx.open_url(&page);
        let title = tf("upd-new-version", &[("version", Arg::Str(&m.version))]);
        match (&self.upd.phase, self.upd.can_install, m.asset()) {
            (Phase::Downloading, _, Some(a)) => {
                let done = self.upd.done.load(Ordering::Relaxed);
                let share = if a.size > 0 { (done as f32 / a.size as f32).clamp(0., 1.) } else { 0. };
                el = el.child(
                    v_flex()
                        .flex_1()
                        .gap(px(6.))
                        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(h_flex().h(px(4.)).w_full().rounded_full().bg(p.track).child(div().h_full().w(relative(share.max(0.01))).rounded_full().bg(p.accent)))
                        .child(div().text_size(px(12.)).text_color(p.text2).child(tf(
                            "upd-downloading",
                            &[("done", Arg::Str(&size_auto(done))), ("total", Arg::Str(&size_auto(a.size)))],
                        ))),
                );
            }
            (Phase::Failed(e), ..) => {
                el = el
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(t("upd-failed")))
                            .child(div().text_size(px(12.)).text_color(p.danger).child(e.clone())),
                    )
                    .child(Button::new("upd-retry").small().label(t("err-retry")).on_click(cx.listener(|this, _, _, cx| this.update_install(cx))))
                    .child(Button::new("upd-page").small().ghost().label(t("upd-release-page")).on_click(open_page));
            }
            (_, Some(Ok(())), Some(_)) => {
                el = el.child(row(title, current)).child(
                    Button::new("upd-go").small().primary().label(t("upd-install")).on_click(cx.listener(|this, _, _, cx| this.update_install(cx))),
                );
            }
            // This copy cannot replace itself (build folder, Program Files, no
            // build for this machine, an unknown manifest schema): the release page.
            (_, can, _) => {
                let why = match can {
                    Some(Err(NoInstall::BuildFolder)) => t("upd-no-install-build"),
                    Some(Err(NoInstall::ReadOnly)) => t("upd-no-install-readonly"),
                    Some(Err(NoInstall::NotBundle)) => t("upd-no-install-bundle"),
                    _ => t("upd-no-install"),
                };
                el = el
                    .child(row(title, format!("{current}. {why}")))
                    .child(Button::new("upd-download").small().primary().label(t("upd-download")).on_click(open_page));
            }
        }
        el
    }

    /// "What's new in Heft 0.2.0", the date, current → new, the notes.
    fn render_release_notes(&mut self, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        let m = self.upd.latest.clone()?;
        let date = crate::i18n::iso_date(&m.pub_date);
        let ver = |label: &'static str, v: String| {
            v_flex()
                .flex_1()
                .px(px(10.))
                .py(px(6.))
                .rounded(px(6.))
                .bg(p.control)
                .child(div().text_size(px(11.)).text_color(p.text3).child(t(label)))
                .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child(v))
        };
        let skip = m.version.clone();
        let skipped = self.settings.update_skip == m.version;
        Some(
            v_flex()
                .gap(px(10.))
                .child(
                    h_flex()
                        .gap_2()
                        .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).child(tf("upd-whats-new", &[("version", Arg::Str(&m.version))])))
                        .child(div().text_size(px(12.)).text_color(p.text3).child(date)),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(ver("upd-current-label", crate::version::SEMVER.to_string()))
                        .child(Icon::new(Ico::ArrowRight).size_4().text_color(p.text3))
                        .child(ver("upd-new-label", m.version.clone())),
                )
                .map(|el| match &self.upd.notes {
                    Some(notes) => el.child(div().text_size(px(13.)).child(TextView::new(notes).selectable(true))),
                    None => el.child(div().text_size(px(12.)).text_color(p.text3).child(t("upd-no-notes"))),
                })
                .when(self.upd.phase != Phase::Installed, |el| {
                    el.child(
                        div()
                            .id("upd-skip")
                            .text_size(px(12.))
                            .text_color(p.text3)
                            .cursor_pointer()
                            .child(if skipped { t("upd-skipped") } else { t("upd-skip") })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.settings.update_skip = if skipped { String::new() } else { skip.clone() };
                                this.settings.save();
                                this.touch(P_ROOT, cx);
                            })),
                    )
                }),
        )
    }

    fn render_update_options(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let auto = self.settings.update_auto;
        h_flex().child(
            h_flex()
                .id("upd-auto")
                .gap_2()
                .cursor_pointer()
                .child(Icon::new(if auto { Ico::SquareCheck } else { Ico::Square }).size_4().text_color(if auto { p.accent } else { p.text3 }))
                .child(div().text_size(px(12.5)).child(t("upd-auto")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.update_auto = !auto;
                    this.settings.save();
                    this.touch(P_ROOT, cx);
                })),
        )
    }

    /// Interface language: the system's or one of those Heft has a file for, by its own name. Applies at once.
    fn render_language(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let chosen = self.settings.lang.clone();
        let label = if chosen.is_empty() && heft_i18n::lang().code == heft_i18n::system_lang().code {
            tf("lang-system", &[("name", Arg::Str(heft_i18n::system_lang().name))])
        } else {
            heft_i18n::lang().name.to_string()
        };
        let me = cx.weak_entity();
        h_flex()
            .gap_3()
            .items_center()
            .child(div().flex_1().text_size(px(12.5)).child(t("lang-label")))
            .child(Button::new("lang").small().outline().label(label).dropdown_menu(move |mut menu, _, _| {
                let system = tf("lang-system", &[("name", Arg::Str(heft_i18n::system_lang().name))]);
                let options = std::iter::once((String::new(), system)).chain(heft_i18n::available().map(|l| (l.code.to_string(), l.name.to_string())));
                for (code, name) in options {
                    let me = me.clone();
                    let checked = code == chosen;
                    menu = menu.item(PopupMenuItem::new(name).checked(checked).on_click(move |_, window, cx| {
                        let _ = me.update(cx, |this, cx| this.set_language(&code, window, cx));
                    }));
                }
                menu
            }))
            .text_color(p.text)
    }
}
