//! Original About Images, contributor credits and model credits.
use super::*;
pub(super) struct AboutState {
    pub tab: u8,
    pub names: u8,
    pub sort: &'static str,
    pub ascending: bool,
    pub table: bool,
    pub focus: FocusHandle,
    pub needs_focus: bool,
}
const SORTS: [(&str, &str); 10] = [
    ("name", "Name (A–Z)"),
    ("prs", "Merged PRs"),
    ("commits", "Commits"),
    ("lines_added", "Lines added"),
    ("lines_deleted", "Lines deleted"),
    ("delta", "Line delta"),
    ("binary_added", "Binary assets added"),
    ("binary_deleted", "Binary assets removed"),
    ("first_commit", "First commit"),
    ("last_commit", "Last commit"),
];
impl ImagesView {
    pub(super) fn open_about(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.about = Some(AboutState {
            tab: 0,
            names: 0,
            sort: "first_commit",
            ascending: true,
            table: false,
            focus: cx.focus_handle(),
            needs_focus: true,
        });
        cx.notify();
    }
    pub(super) fn about_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let state = self.about.as_mut()?;
        if state.needs_focus {
            state.needs_focus = false;
            window.focus(&state.focus);
        }
        let (tab, names, sort, ascending, table, focus) = (
            state.tab,
            state.names,
            state.sort,
            state.ascending,
            state.table,
            state.focus.clone(),
        );
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let data = credits::embedded();
        let tabs = components::row().gap(scaled(4.)).children(
            ["About", "Contributors", "Models"]
                .into_iter()
                .enumerate()
                .map(|(index, label)| {
                    button(
                        ("images-about-tab", index),
                        label,
                        p,
                        if tab as usize == index {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(state) = &mut this.about {
                            state.tab = index as u8;
                        }
                        cx.notify();
                    }))
                }),
        );
        let mut body = components::column().gap(scaled(10.));
        if tab == 0 {
            let manifest: toml::Value =
                toml::from_str(include_str!("../../../../lightcraft/Cargo.toml"))
                    .unwrap_or(toml::Value::Table(Default::default()));
            let version = manifest
                .get("workspace")
                .and_then(|v| v.get("package"))
                .and_then(|v| v.get("version"))
                .and_then(toml::Value::as_str)
                .unwrap_or("unknown");
            body = body
                .child(div().text_size(scaled(20.)).child("Polymath Images"))
                .child(format!(
                    "LightCraft engine {version} — a pure-Rust photo library and raw developer."
                ))
                .child("MIT OR Apache-2.0. Icons: original.");
        } else if tab == 1 {
            body = body.child(
                components::row()
                    .flex_wrap()
                    .gap(scaled(4.))
                    .child("Show")
                    .children(
                        ["Username", "Display name", "Real name"]
                            .into_iter()
                            .enumerate()
                            .map(|(index, label)| {
                                button(
                                    ("images-credit-names", index),
                                    label,
                                    p,
                                    if names as usize == index {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(state) = &mut this.about {
                                            state.names = index as u8;
                                        }
                                        cx.notify();
                                    },
                                ))
                            }),
                    ),
            );
            body = body.child(
                components::row()
                    .flex_wrap()
                    .gap(scaled(4.))
                    .child("Sort")
                    .children(SORTS.into_iter().map(|(key, label)| {
                        button(
                            key,
                            label,
                            p,
                            if sort == key {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(state) = &mut this.about {
                                state.sort = key;
                                state.ascending =
                                    matches!(key, "name" | "first_commit" | "last_commit");
                            }
                            cx.notify();
                        }))
                    }))
                    .child(
                        button(
                            "images-credit-order",
                            if ascending { "▲" } else { "▼" },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(state) = &mut this.about {
                                state.ascending = !state.ascending;
                            }
                            cx.notify();
                        })),
                    )
                    .children([(false, "Grab bag"), (true, "Table")].into_iter().map(
                        |(value, label)| {
                            button(
                                label,
                                label,
                                p,
                                if table == value {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Some(state) = &mut this.about {
                                        state.table = value;
                                    }
                                    cx.notify();
                                },
                            ))
                        },
                    )),
            );
            body = body.child(format!(
                "{} contributors · {} commits",
                data.people.len(),
                data.total
            ));
            let people = credits::sorted(data, names, sort, ascending);
            if table {
                let mut rows = components::column().min_w(scaled(1140.)).gap(scaled(4.));
                rows = rows.child(
                    components::row().gap(scaled(8.)).bg(p.hover).children(
                        [
                            "Name", "PRs", "Commits", "+LOC", "−LOC", "ΔLOC", "+Bin", "−Bin",
                            "First", "Last",
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, label)| {
                            let key = SORTS[index].0;
                            button(
                                ("image-credits-heading", index),
                                format!(
                                    "{label}{}",
                                    if sort == key {
                                        if ascending { " ▲" } else { " ▼" }
                                    } else {
                                        ""
                                    }
                                ),
                                p,
                                ButtonVariant::Ghost,
                            )
                            .w(scaled(if index == 0 {
                                180.
                            } else if index >= 8 {
                                110.
                            } else {
                                80.
                            }))
                            .flex_shrink_0()
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Some(state) = &mut this.about {
                                        if state.sort == key {
                                            state.ascending = !state.ascending;
                                        } else {
                                            state.sort = key;
                                            state.ascending = matches!(
                                                key,
                                                "name" | "first_commit" | "last_commit"
                                            );
                                        }
                                    }
                                    cx.notify();
                                },
                            ))
                        }),
                    ),
                );
                for person in people {
                    let number = |key: &str| person.stats[key].as_u64().unwrap_or(0);
                    rows = rows.child(credit_row(
                        &[
                            person.name(names),
                            number("prs").to_string(),
                            number("commits").to_string(),
                            number("lines_added").to_string(),
                            number("lines_deleted").to_string(),
                            (i128::from(number("lines_added"))
                                - i128::from(number("lines_deleted")))
                            .to_string(),
                            number("binary_added").to_string(),
                            number("binary_deleted").to_string(),
                            person.stats["first_commit"]
                                .as_str()
                                .unwrap_or_default()
                                .to_owned(),
                            person.stats["last_commit"]
                                .as_str()
                                .unwrap_or_default()
                                .to_owned(),
                        ],
                        p,
                        false,
                    ));
                }
                body = body.child(rows);
            } else {
                body = body.child(components::row().flex_wrap().gap(scaled(12.)).children(
                    people.into_iter().enumerate().map(|(index, person)| {
                        div().child(format!(
                            "{}{}",
                            if index > 0 { "· " } else { "" },
                            person.name(names)
                        ))
                    }),
                ));
            }
        } else {
            let mut rows = components::column()
                .min_w(scaled(800.))
                .gap(scaled(5.))
                .child(credit_row(
                    &[
                        "Company",
                        "Model",
                        "Version",
                        "Commits",
                        "% of all commits",
                        "Lines +/−",
                    ]
                    .map(str::to_owned),
                    p,
                    true,
                ));
            for model in &data.models {
                let commits = model["commits"].as_u64().unwrap_or(0);
                rows = rows.child(credit_row(
                    &[
                        model["company"].as_str().unwrap_or_default().to_owned(),
                        model["model"].as_str().unwrap_or_default().to_owned(),
                        model["version"].as_str().unwrap_or_default().to_owned(),
                        commits.to_string(),
                        format!("{:.0}%", 100. * commits as f64 / data.total.max(1) as f64),
                        format!(
                            "+{} / −{}",
                            model["lines_added"].as_u64().unwrap_or(0),
                            model["lines_deleted"].as_u64().unwrap_or(0)
                        ),
                    ],
                    p,
                    false,
                ));
            }
            body = body.child(rows);
        }
        let width =
            (f32::from(window.viewport_size().width) - 32.).clamp(240., f32::from(scaled(680.)));
        let height = (f32::from(window.viewport_size().height) - 160.).max(160.);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.2))
                .key_context("ImagesAboutDialog")
                .track_focus(&focus)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        this.about = None;
                        window.focus(&this.focus);
                        cx.notify();
                        cx.stop_propagation();
                    }
                }))
                .child(
                    components::column()
                        .w(px(width))
                        .max_h(px(height))
                        .min_h_0()
                        .p(scaled(16.))
                        .gap(scaled(12.))
                        .bg(p.surface)
                        .rounded(scaled(6.))
                        .border_1()
                        .border_color(p.line)
                        .shadow_lg()
                        .child(div().text_size(scaled(18.)).child("About Images"))
                        .child(tabs)
                        .child(
                            div()
                                .id(("images-about-scroll", tab as usize))
                                .min_h_0()
                                .overflow_scroll()
                                .child(body),
                        )
                        .child(
                            components::row().flex_shrink_0().justify_end().child(
                                button("images-about-close", "Close", p, ButtonVariant::Primary)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.about = None;
                                        window.focus(&this.focus);
                                        cx.notify();
                                    })),
                            ),
                        ),
                )
                .into_any_element(),
        )
    }
}
fn credit_row(cells: &[String], p: Palette, heading: bool) -> Div {
    components::row()
        .gap(scaled(8.))
        .py(scaled(5.))
        .bg(if heading { p.hover } else { p.surface })
        .children(cells.iter().enumerate().map(|(index, text)| {
            div()
                .w(scaled(if cells.len() == 10 {
                    if index == 0 {
                        180.
                    } else if index >= 8 {
                        110.
                    } else {
                        80.
                    }
                } else {
                    match index {
                        0 => 140.,
                        1 => 150.,
                        2 | 3 => 80.,
                        4 => 140.,
                        _ => 160.,
                    }
                }))
                .flex_shrink_0()
                .child(text.clone())
        }))
}
