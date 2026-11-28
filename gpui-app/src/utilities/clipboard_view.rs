//! The existing Clipboard History list/detail arrangement in GPUI.
use super::*;
use gpui::{Div, uniform_list};

impl ClipboardView {
    fn clip_preview(&self, clip: &Clip, p: Palette) -> gpui::Stateful<Div> {
        let mut preview = div()
            .id("clipboard-preview")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .p(scaled(4.0));
        if let Some(text) = &clip.text {
            preview = preview.child(
                div()
                    .font_family("monospace")
                    .text_size(scaled(13.0))
                    .child(text.clone()),
            );
        } else if let Some(files) = &clip.files {
            preview = preview.child(components::column().children(files.iter().map(|file| {
                components::row()
                    .child(components::icon("file", p.muted, 16.0))
                    .child(file.clone())
            })));
        } else if let Some(name) = clip.image_name.as_deref().filter(|name| safe_image(name)) {
            let folder = if history_folder().join("history.json").exists() {
                history_folder()
            } else {
                legacy_folder()
            };
            let image = bounded(&folder.join("Images").join(name), 8 * 1024 * 1024)
                .ok()
                .and_then(|bytes| {
                    let dimensions = image::ImageReader::new(std::io::Cursor::new(&bytes))
                        .with_guessed_format()
                        .ok()?
                        .into_dimensions()
                        .ok()?;
                    if u64::from(dimensions.0) * u64::from(dimensions.1) > 16_777_216 {
                        return None;
                    }
                    Some(std::sync::Arc::new(Image::from_bytes(
                        ImageFormat::Png,
                        bytes,
                    )))
                });
            preview = if let Some(image) = image {
                preview.child(
                    gpui::img(image)
                        .w_full()
                        .h(scaled(270.0))
                        .object_fit(gpui::ObjectFit::Contain),
                )
            } else {
                preview.child("Image preview is unavailable.")
            };
        }
        preview
    }
}
impl Render for ClipboardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        let narrow = window.viewport_size().width < scaled(720.0);
        let query = self.query.read(cx).text().to_lowercase();
        let visible: Vec<usize> = self
            .clips
            .iter()
            .enumerate()
            .filter(|(_, clip)| {
                (self.filter == "All" || clip.kind == self.filter)
                    && (query.is_empty()
                        || format!(
                            "{} {} {}",
                            clip.title,
                            clip.text.as_deref().unwrap_or(""),
                            clip.source
                        )
                        .to_lowercase()
                        .contains(&query))
            })
            .map(|(index, _)| index)
            .collect();
        if !visible
            .iter()
            .any(|index| self.selected.as_ref() == Some(&self.clips[*index].id))
        {
            self.selected = visible.first().map(|index| self.clips[*index].id.clone());
        }
        let mut entries: Vec<(Option<usize>, String)> = Vec::new();
        for pinned in [true, false] {
            let group: Vec<usize> = visible
                .iter()
                .copied()
                .filter(|index| self.clips[*index].pinned == pinned)
                .collect();
            if pinned && group.is_empty() {
                continue;
            }
            entries.push((
                None,
                format!(
                    "{} · {}",
                    if pinned { "PINNED" } else { "RECENT" },
                    group.len()
                ),
            ));
            entries.extend(group.into_iter().map(|index| (Some(index), String::new())));
        }
        let mut list = div()
            .id("clipboard-list-pane")
            .bg(p.surface)
            .p(scaled(11.0))
            .min_h_0()
            .when(!narrow, |list| {
                list.w(scaled(345.0)).h_full().flex_shrink_0()
            })
            .when(narrow, |list| {
                list.w_full().h(scaled(220.0)).flex_shrink_0()
            });
        if visible.is_empty() {
            list = list.child(components::empty_state(
                if query.is_empty() && self.filter == "All" {
                    "Your next copy starts here"
                } else {
                    "No matching clips"
                },
                if query.is_empty() && self.filter == "All" {
                    "Enable capture to save text, images and file links on this Mac."
                } else {
                    "Try another search or type filter."
                },
                p,
            ));
        } else {
            list = list.child(
                uniform_list(
                    "clipboard-library-list",
                    entries.len(),
                    cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                        range
                            .map(|row| {
                                let (index, title) = &entries[row];
                                if let Some(index) = index {
                                    let Some(clip) = this.clips.get(*index) else {
                                        return div().h(scaled(47.0));
                                    };
                                    let id = clip.id.clone();
                                    let selected = this.selected.as_ref() == Some(&id);
                                    div().h(scaled(47.0)).child(
                                        components::button(
                                            ("clipboard-row", *index),
                                            "",
                                            p,
                                            if selected {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                        )
                                        .w_full()
                                        .h(scaled(47.0))
                                        .justify_start()
                                        .px(scaled(11.0))
                                        .child(components::icon("copy", p.accent, 18.0))
                                        .child(
                                            components::column()
                                                .flex_1()
                                                .gap(scaled(3.0))
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(scaled(12.5))
                                                        .child(clip.title.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(scaled(10.5))
                                                        .text_color(p.muted)
                                                        .child(clip.source.clone()),
                                                ),
                                        )
                                        .when(clip.pinned, |row| {
                                            row.child(components::icon("pin", p.accent, 12.0))
                                        })
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.selected = Some(id.clone());
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                } else {
                                    div()
                                        .h(scaled(47.0))
                                        .flex()
                                        .items_center()
                                        .px(scaled(9.0))
                                        .text_size(scaled(10.0))
                                        .text_color(p.muted)
                                        .child(title.clone())
                                }
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .size_full(),
            );
        }
        let mut detail = components::column()
            .p(scaled(20.0))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .when(narrow, |detail| {
                detail.w_full().h(scaled(400.0)).flex_shrink_0()
            });
        if let Some((index, clip)) = self
            .clips
            .iter()
            .enumerate()
            .find(|(_, clip)| self.selected.as_ref() == Some(&clip.id))
        {
            let id = clip.id.clone();
            let delete_id = id.clone();
            detail = detail
                .child(
                    components::row()
                        .justify_between()
                        .flex_wrap()
                        .child(
                            div()
                                .text_size(scaled(10.0))
                                .text_color(p.accent)
                                .child(clip.kind.to_uppercase()),
                        )
                        .child(components::caption(clip.copied_at.clone(), p)),
                )
                .child(self.clip_preview(clip, p))
                .child(div().w_full().h(scaled(1.0)).bg(p.line))
                .child(
                    components::row()
                        .justify_between()
                        .child(components::caption("Copied from", p))
                        .child(clip.source.clone()),
                )
                .child(
                    components::row()
                        .justify_between()
                        .child(components::caption("Type", p))
                        .child(clip.kind.clone()),
                )
                .when(clip.text.is_some(), |detail| {
                    detail.child(
                        components::row()
                            .justify_between()
                            .child(components::caption("Characters", p))
                            .child(
                                clip.text
                                    .as_deref()
                                    .unwrap_or("")
                                    .chars()
                                    .count()
                                    .to_string(),
                            ),
                    )
                })
                .when(clip.files.is_some(), |detail| {
                    detail.child(
                        components::row()
                            .justify_between()
                            .child(components::caption("Files", p))
                            .child(clip.files.as_ref().map_or(0, Vec::len).to_string()),
                    )
                })
                .child(
                    components::row()
                        .flex_wrap()
                        .child(
                            components::button(
                                "clipboard-pin",
                                if clip.pinned { "Unpin" } else { "Pin" },
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| this.mutate(Some(id.clone()), false, cx),
                            )),
                        )
                        .child(
                            components::button(
                                "clipboard-copy",
                                "Copy",
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| this.restore(index, cx))),
                        )
                        .child(
                            components::button(
                                "clipboard-delete",
                                "Delete",
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.mutate(Some(delete_id.clone()), true, cx)
                                },
                            )),
                        ),
                );
        } else {
            detail = detail
                .items_center()
                .justify_center()
                .child(components::icon("copy", p.accent, 42.0))
                .child(components::section_header("Choose a clip to preview", p));
        }
        components::column()
            .size_full()
            .min_h_0()
            .gap(scaled(0.0))
            .bg(p.canvas)
            .text_color(p.ink)
            .child(
                components::row()
                    .flex_wrap()
                    .flex_shrink_0()
                    .px(scaled(18.0))
                    .py(scaled(14.0))
                    .gap(scaled(13.0))
                    .child(components::icon("copy", p.accent, 30.0))
                    .child(
                        components::column()
                            .gap(scaled(2.0))
                            .child(components::section_header("Clipboard History", p))
                            .child(components::caption(
                                format!("{} saved · on this Mac", self.clips.len()),
                                p,
                            )),
                    )
                    .child(
                        components::column()
                            .w(scaled(210.0))
                            .gap(scaled(3.0))
                            .child(components::caption("Search clips", p))
                            .child(self.query.clone()),
                    )
                    .child(
                        components::row().flex_wrap().children(
                            ["All", "Text", "Images", "Files"]
                                .into_iter()
                                .enumerate()
                                .map(|(index, filter)| {
                                    components::button(
                                        ("clipboard-filter", index),
                                        if filter == "All" { "All types" } else { filter },
                                        p,
                                        if self.filter == filter {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.filter = filter;
                                            this.selected = None;
                                            cx.notify();
                                        },
                                    ))
                                }),
                        ),
                    ),
            )
            .child(div().w_full().h(scaled(1.0)).bg(p.line))
            .child(
                div()
                    .id("clipboard-library")
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .when(narrow, |body| body.flex_col().overflow_y_scroll())
                    .child(list)
                    .child(detail),
            )
            .child(div().w_full().h(scaled(1.0)).bg(p.line))
            .child(
                components::row()
                    .flex_shrink_0()
                    .flex_wrap()
                    .justify_between()
                    .px(scaled(18.0))
                    .py(scaled(10.0))
                    .child(components::caption(self.helper.status.clone(), p))
                    .child(
                        components::row()
                            .flex_wrap()
                            .child(
                                components::button(
                                    "clipboard-enable",
                                    if self.helper.enabled {
                                        "Pause capture"
                                    } else {
                                        "Enable capture"
                                    },
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.enable(cx))),
                            )
                            .child(
                                components::button(
                                    "clipboard-popup",
                                    "Open clipboard popup",
                                    p,
                                    ButtonVariant::Secondary,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.show_popup(cx))),
                            )
                            .child(
                                components::button(
                                    "clipboard-clear",
                                    "Clear recents",
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.mutate(None, true, cx)),
                                ),
                            ),
                    ),
            )
            .when(!self.notice.is_empty(), |body| {
                body.child(
                    div()
                        .px(scaled(18.0))
                        .pb(scaled(8.0))
                        .text_color(p.danger)
                        .child(self.notice.clone()),
                )
            })
    }
}
