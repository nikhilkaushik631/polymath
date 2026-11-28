// Original Chart Data and Slide Size dialogs from Slides ui-egui/dialogs.rs.
struct SlideChartDraft {
    id: deckcraft_engine::model::ShapeId,
    cells: Vec<Vec<Entity<TextInput>>>,
}
impl SlideChartDraft {
    fn new(
        id: deckcraft_engine::model::ShapeId,
        chart: &deckcraft_engine::model::chart::Chart,
        dark: bool,
        cx: &mut Context<EditorView>,
    ) -> Self {
        let mut values = vec![
            std::iter::once(String::new())
                .chain(chart.series.iter().map(|s| s.name.clone()))
                .collect::<Vec<_>>(),
        ];
        for (index, category) in chart.categories.iter().enumerate() {
            values.push(
                std::iter::once(category.clone())
                    .chain(chart.series.iter().map(|s| {
                        s.values
                            .get(index)
                            .copied()
                            .flatten()
                            .map(|v| v.to_string())
                            .unwrap_or_default()
                    }))
                    .collect(),
            );
        }
        let cells = values
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|value| cx.new(|cx| TextInput::new(&value, dark, cx)))
                    .collect()
            })
            .collect();
        Self { id, cells }
    }
    fn params(&self, cx: &App) -> Value {
        let categories = self
            .cells
            .iter()
            .skip(1)
            .map(|row| row.first().map(|c| c.read(cx).text()).unwrap_or(""))
            .collect::<Vec<_>>();
        let series=self.cells.first().into_iter().flatten().skip(1).enumerate().map(|(column,cell)|json!({"name":cell.read(cx).text(),"values":self.cells.iter().skip(1).map(|row|row.get(column+1).and_then(|c|c.read(cx).text().trim().parse::<f64>().ok()).filter(|n|n.is_finite())).collect::<Vec<_>>()})).collect::<Vec<_>>();
        json!({"id":self.id.0,"categories":categories,"series":series})
    }
}
impl EditorView {
    fn slides_chart_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let id = match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|s| s.selection.shapes.first().copied()),
            _ => None,
        };
        let types = deckcraft_engine::model::chart::ChartType::MAIN
            .into_iter()
            .map(|kind| {
                (
                    kind.label().to_owned(),
                    "chart.type",
                    json!({"id":id.map(|id|id.0),"type":format!("{kind:?}")}),
                )
            })
            .collect();
        ui::row()
            .gap(scaled(8.))
            .child(self.slides_menu_button("Change Chart Type", "change-chart-type", types, p, cx))
            .child(self.slide_dialog_button(
                "Edit Data",
                "edit-data",
                SlideDialogKind::ChartData,
                p,
                cx,
            ))
            .child(self.slides_contextual_arrange(p, cx))
    }
    fn slides_chart_dialog_content(
        &self,
        dialog: &SlideDialog,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(chart) = &dialog.chart else {
            return ui::column().child("Select a chart first.");
        };
        let mut grid = ui::column().gap(scaled(3.));
        for row in &chart.cells {
            let mut line = ui::row().gap(scaled(3.));
            for cell in row {
                line = line.child(div().w(scaled(70.)).flex_shrink_0().child(cell.clone()));
            }
            grid = grid.child(line);
        }
        ui::column()
            .gap(scaled(8.))
            .child("Edit the data: first row = series names, first column = categories.")
            .child(
                div()
                    .id("slide-chart-grid")
                    .w_full()
                    .overflow_x_scroll()
                    .child(grid),
            )
            .child(
                ui::row().gap(scaled(4.)).children(
                    [(false, "+ Row"), (true, "+ Series")]
                        .into_iter()
                        .map(|(series, label)| {
                            button(label, label, p, ButtonVariant::Ghost).on_click(cx.listener(
                                move |this, _, _, cx| {
                                    let Some(chart) = this
                                        .slides_ui
                                        .dialog
                                        .as_mut()
                                        .and_then(|d| d.chart.as_mut())
                                    else {
                                        return;
                                    };
                                    if series {
                                        for row in &mut chart.cells {
                                            row.push(
                                                cx.new(|cx| TextInput::new("", this.dark, cx)),
                                            );
                                        }
                                    } else {
                                        let count = chart.cells.first().map_or(2, Vec::len);
                                        chart.cells.push(
                                            (0..count)
                                                .map(|_| {
                                                    cx.new(|cx| TextInput::new("", this.dark, cx))
                                                })
                                                .collect(),
                                        );
                                    }
                                    cx.notify();
                                },
                            ))
                        }),
                ),
            )
    }
    fn slides_size_dialog_content(
        &self,
        dialog: &SlideDialog,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut presets = ui::column().gap(scaled(2.));
        for (label, width, height) in deckcraft_engine::model::defaults::SLIDE_SIZES {
            presets = presets.child(
                button(
                    *label,
                    *label,
                    p,
                    if dialog.options["preset"].as_str() == Some(*label) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(d) = &mut this.slides_ui.dialog {
                        d.options["preset"] = json!(label);
                        d.options["presetOpen"] = json!(false);
                        d.name.update(cx, |input, cx| {
                            input.set_text(&format!("{:.2}", width / 72.), cx)
                        });
                        d.slides.update(cx, |input, cx| {
                            input.set_text(&format!("{:.2}", height / 72.), cx)
                        });
                    }
                    cx.notify();
                })),
            );
        }
        let maximize = dialog.options["maximize"].as_bool().unwrap_or(false);
        ui::column()
            .gap(scaled(6.))
            .child("Slides sized for:")
            .child(
                button(
                    "slide-size-presets",
                    format!(
                        "{} ▾",
                        dialog.options["preset"].as_str().unwrap_or("Custom")
                    ),
                    p,
                    ButtonVariant::Secondary,
                )
                .justify_start()
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(d) = &mut this.slides_ui.dialog {
                        d.options["presetOpen"] =
                            json!(!d.options["presetOpen"].as_bool().unwrap_or(false));
                    }
                    cx.notify();
                })),
            )
            .when(
                dialog.options["presetOpen"].as_bool().unwrap_or(false),
                |column| {
                    column.child(
                        div()
                            .id("slide-size-preset-menu")
                            .max_h(scaled(180.))
                            .overflow_y_scroll()
                            .border_1()
                            .border_color(p.line)
                            .child(presets),
                    )
                },
            )
            .child(ui::caption("Width (in):", p))
            .child(dialog.name.clone())
            .child(ui::caption("Height (in):", p))
            .child(dialog.slides.clone())
            .child(
                button("slide-size-scale", "", p, ButtonVariant::Ghost)
                    .child(slides_icon(
                        if maximize { "check" } else { "square" },
                        p.ink,
                        14.,
                    ))
                    .child("Maximize content (else ensure fit)")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(d) = &mut this.slides_ui.dialog {
                            d.options["maximize"] = json!(!maximize);
                        }
                        cx.notify();
                    })),
            )
    }
}
