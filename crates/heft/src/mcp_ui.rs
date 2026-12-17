//! "Connect to your AI agent" in the About page: copies the text that tells the person's own agent
//! (Claude Code, Codex...) how to register `heft mcp` (heft_ai::mcp::connect_text).

use crate::app::{HeftApp, P_ROOT};
use crate::i18n::t;
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::Button;
use gpui_kit::component::*;
use gpui_kit::*;
use std::time::Duration;

impl HeftApp {
    pub(crate) fn render_mcp_connect(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let copied = self.upd.mcp_copied;
        h_flex()
            .gap_3()
            .items_center()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(div().text_size(px(12.5)).child(t("mcp-connect-title")))
                    .child(div().text_size(px(11.5)).text_color(p.text2).child(if copied { t("mcp-connect-copied") } else { t("mcp-connect-hint") })),
            )
            .child(
                Button::new("mcp-copy")
                    .small()
                    .outline()
                    .icon(Icon::new(if copied { Ico::Check } else { Ico::Copy }))
                    .label(t("mcp-connect-copy"))
                    .on_click(cx.listener(|this, _, _, cx| this.copy_mcp_text(cx))),
            )
    }

    fn copy_mcp_text(&mut self, cx: &mut Context<Self>) {
        let Ok(exe) = std::env::current_exe() else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(heft_ai::mcp::connect_text(&exe)));
        self.upd.mcp_copied = true;
        self.upd.mcp_seq += 1;
        let seq = self.upd.mcp_seq;
        self.touch(P_ROOT, cx);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            let _ = this.update(cx, |this, cx| {
                if this.upd.mcp_seq == seq {
                    this.upd.mcp_copied = false;
                    this.touch(P_ROOT, cx);
                }
            });
        })
        .detach();
    }
}
