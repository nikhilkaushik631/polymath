//! Password entry stays local and is discarded after each unlock attempt.
use crate::{
    components::{self as ui, ButtonVariant},
    editors::input::{Submitted, TextInput},
    pdf::PdfDocument,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{Context, Entity, EventEmitter, Render, Window, div, prelude::*};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub struct Unlocked {
    pub session: Arc<Mutex<PdfDocument>>,
}
pub struct PasswordView {
    path: PathBuf,
    dark: bool,
    input: Entity<TextInput>,
    busy: bool,
    notice: Option<String>,
}
impl EventEmitter<Unlocked> for PasswordView {}
impl PasswordView {
    pub fn new(path: PathBuf, dark: bool, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            let mut input = TextInput::new("", dark, cx);
            input.set_masked(true, cx);
            input
        });
        cx.subscribe(&input, |this, _, _: &Submitted, cx| this.unlock(cx))
            .detach();
        Self {
            path,
            dark,
            input,
            busy: false,
            notice: None,
        }
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            self.input.update(cx, |input, cx| input.set_dark(dark, cx));
            cx.notify();
        }
    }
    fn unlock(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let password = self.input.read(cx).text().to_owned();
        let path = self.path.clone();
        self.input.update(cx, |input, cx| input.set_text("", cx));
        self.busy = true;
        self.notice = None;
        let task = cx.background_executor().spawn(async move {
            PdfDocument::open(&path, Some(&password)).map(|document| Arc::new(Mutex::new(document)))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(session) => cx.emit(Unlocked { session }),
                    Err(error) => this.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
impl Render for PasswordView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        ui::workspace(p).justify_center().items_center().p(scaled(24.0)).child(
            ui::surface(p).w_full().max_w(scaled(420.0))
                .child(ui::section_header("Unlock PDF", p))
                .child(ui::caption("This document needs a password. It is used only on this Mac and is not saved.", p))
                .child(div().h(gpui::px(38.0)).flex_shrink_0().child(self.input.clone()))
                .when_some(self.notice.clone(), |panel, notice| panel.child(div().text_color(p.danger).child(notice)))
                .child(if self.busy { ui::disabled_button("Unlocking…", p).into_any_element() } else { ui::button("pdf-unlock", "Unlock", p, ButtonVariant::Primary).on_click(cx.listener(|this, _, _, cx| this.unlock(cx))).into_any_element() })
        )
    }
}
