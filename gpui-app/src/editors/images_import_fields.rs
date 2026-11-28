//! Original Import review option controls, retained as a native scrollable form.
use super::*;

impl ImagesView {
    pub(super) fn import_field(&self, key: &'static str, label: &'static str) -> Div {
        components::row()
            .flex_wrap()
            .gap(scaled(8.))
            .child(div().w(scaled(100.)).flex_shrink_0().child(label))
            .child(
                div().flex_1().min_w(scaled(160.)).children(
                    self.import_dialog
                        .as_ref()
                        .and_then(|dialog| dialog.fields.get(key))
                        .cloned(),
                ),
            )
    }
    pub(super) fn import_choice(
        &self,
        key: &'static str,
        label: &'static str,
        choices: Vec<(String, String)>,
        selected: String,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let shown = choices
            .iter()
            .find(|(value, _)| *value == selected)
            .map(|(_, label)| label.clone())
            .unwrap_or_else(|| "None".into());
        let open = self
            .import_dialog
            .as_ref()
            .is_some_and(|dialog| dialog.picker == Some(key));
        let mut options = components::column().flex_1().min_w(scaled(160.)).child(
            button(
                SharedString::from(format!("images-import-choice-{key}")),
                format!("{shown}  ▾"),
                p,
                ButtonVariant::Secondary,
            )
            .justify_start()
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(dialog) = &mut this.import_dialog {
                    dialog.picker = if dialog.picker == Some(key) {
                        None
                    } else {
                        Some(key)
                    };
                }
                cx.notify();
            })),
        );
        if open {
            options = options.child(
                div()
                    .id(SharedString::from(format!(
                        "images-import-choice-options-{key}"
                    )))
                    .max_h(scaled(170.))
                    .overflow_y_scroll()
                    .border_1()
                    .border_color(p.line)
                    .child(
                        components::column().children(choices.into_iter().enumerate().map(
                            |(index, (value, label))| {
                                button(
                                    (key, index),
                                    label,
                                    p,
                                    if value == selected {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                )
                                .justify_start()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(dialog) = &mut this.import_dialog {
                                            let review = &mut dialog.review;
                                            match key {
                                                "organize" => {
                                                    review.organize = value.clone();
                                                    if value == "custom"
                                                        && review.folder_template.is_empty()
                                                    {
                                                        review.folder_template =
                                                            "{date:%Y}/{date:%Y%m%d}".into();
                                                        if let Some(input) =
                                                            dialog.fields.get("folderTemplate")
                                                        {
                                                            input.update(cx, |input, cx| {
                                                                input.set_text(
                                                                    &review.folder_template,
                                                                    cx,
                                                                )
                                                            });
                                                        }
                                                    }
                                                }
                                                "deleted" => review.set_on_deleted(&value),
                                                "album" => {
                                                    review.album = value.parse().ok();
                                                    review.new_album = if value == "new" {
                                                        "Imported Photos".into()
                                                    } else {
                                                        String::new()
                                                    };
                                                    if value == "new"
                                                        && let Some(input) =
                                                            dialog.fields.get("albumName")
                                                    {
                                                        input.update(cx, |input, cx| {
                                                            input.set_text("Imported Photos", cx)
                                                        });
                                                    }
                                                }
                                                "preset" => review.preset = value.clone(),
                                                "metadata" => {
                                                    review.metadata_preset = value.clone()
                                                }
                                                _ => {}
                                            }
                                            dialog.picker = None;
                                            dialog.error.clear();
                                        }
                                        cx.notify();
                                    },
                                ))
                            },
                        )),
                    ),
            );
        }
        components::row()
            .items_start()
            .flex_wrap()
            .gap(scaled(8.))
            .child(
                div()
                    .w(scaled(100.))
                    .flex_shrink_0()
                    .pt(scaled(5.))
                    .child(label),
            )
            .child(options)
    }
    pub(super) fn choose_import_destination(&mut self, cx: &mut Context<Self>) {
        let generation = self.import_dialog.as_ref().map(|dialog| dialog.generation);
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Import destination".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.first() else { return };
            let destination = path.to_string_lossy().to_string();
            let _ = this.update(cx, |this, cx| {
                if let Some(dialog) = &mut this.import_dialog
                    && Some(dialog.generation) == generation
                {
                    dialog.review.destination = destination;
                    dialog.error.clear();
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
