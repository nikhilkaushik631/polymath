//! Original Export dialog fields. Values remain typed engine options.
use super::export_options::ExportDialog;
use super::*;

impl ImagesView {
    pub(super) fn export_choice<T: Copy + PartialEq + 'static>(
        &self,
        label: &'static str,
        choices: &[(T, &'static str)],
        selected: T,
        set: fn(&mut ExportDialog, T),
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        components::row()
            .items_start()
            .flex_wrap()
            .gap(scaled(6.0))
            .child(
                div()
                    .w(scaled(124.0))
                    .flex_shrink_0()
                    .pt(scaled(5.0))
                    .child(label),
            )
            .child(
                components::row()
                    .flex_1()
                    .min_w(scaled(170.0))
                    .flex_wrap()
                    .gap(scaled(4.0))
                    .children(
                        choices
                            .iter()
                            .copied()
                            .enumerate()
                            .map(|(index, (value, text))| {
                                button(
                                    (label, index),
                                    text,
                                    p,
                                    if value == selected {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                )
                                .h(scaled(28.0))
                                .px(scaled(8.0))
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(dialog) = &mut this.export_dialog {
                                            set(dialog, value);
                                            dialog.error.clear();
                                            cx.notify();
                                        }
                                    },
                                ))
                            }),
                    ),
            )
    }
    pub(super) fn export_field(&self, key: &'static str, label: &'static str, p: Palette) -> Div {
        let input = self
            .export_dialog
            .as_ref()
            .and_then(|dialog| dialog.fields.get(key))
            .cloned();
        components::row()
            .flex_wrap()
            .gap(scaled(6.0))
            .child(div().w(scaled(124.0)).flex_shrink_0().child(label))
            .child(
                div()
                    .flex_1()
                    .min_w(scaled(170.0))
                    .text_color(p.ink)
                    .children(input),
            )
    }
    pub(super) fn export_check(
        &self,
        id: &'static str,
        label: &'static str,
        checked: bool,
        set: fn(&mut ExportDialog, bool),
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        button(
            id,
            format!("{} {label}", if checked { "☑" } else { "☐" }),
            p,
            ButtonVariant::Ghost,
        )
        .h(scaled(28.0))
        .justify_start()
        .px(scaled(2.0))
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(dialog) = &mut this.export_dialog {
                set(dialog, !checked);
                dialog.error.clear();
                cx.notify();
            }
        }))
    }
    pub(super) fn choose_export_folder(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Export folder".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.first() else { return };
            let path = path.to_string_lossy().to_string();
            let _ = this.update(cx, |this, cx| {
                if let Some(dialog) = &mut this.export_dialog {
                    if let Some(input) = dialog.fields.get("folder") {
                        input.update(cx, |input, cx| input.set_text(&path, cx));
                    }
                    dialog.error.clear();
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn choose_watermark_graphic(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Watermark graphic".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.first() else { return };
            let path = path.to_string_lossy().to_string();
            let _ = this.update(cx, |this, cx| {
                if let Some(dialog) = &mut this.export_dialog {
                    if let Some(input) = dialog.fields.get("graphic") {
                        input.update(cx, |input, cx| input.set_text(&path, cx));
                    }
                    dialog.error.clear();
                }
                cx.notify();
            });
        })
        .detach();
    }
}
