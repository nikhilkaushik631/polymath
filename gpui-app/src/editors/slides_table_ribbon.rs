// Original contextual table ribbons from Slides ui-egui/ribbon.rs.
fn slide_table_style_preview(
    id: &str,
    scheme: &deckcraft_color::ColorScheme,
    width: f32,
    height: f32,
) -> Div {
    use deckcraft_color::{Rgba, SchemeSlot};
    let slot = match id.rsplit('-').next().unwrap_or("accent1") {
        "accent2" => SchemeSlot::Accent2,
        "accent3" => SchemeSlot::Accent3,
        "accent4" => SchemeSlot::Accent4,
        "accent5" => SchemeSlot::Accent5,
        "accent6" => SchemeSlot::Accent6,
        "tx1" => SchemeSlot::Dk1,
        _ => SchemeSlot::Accent1,
    };
    let accent = scheme.get(slot);
    let kind = id.split('-').next().unwrap_or("");
    let color = |c: Rgba| rgba(u32::from_be_bytes([c.r, c.g, c.b, c.a]));
    let mut table = ui::column()
        .w(scaled(width))
        .h(scaled(height))
        .flex_shrink_0()
        .gap_0();
    for row in 0..4 {
        let fill = match (kind, row) {
            ("none", _) | ("grid", _) | ("light1", 0) | ("light2", _) => Rgba::WHITE,
            ("dark1", 0) => Rgba::BLACK,
            ("dark1", _) => accent.lerp(Rgba::BLACK, 0.3),
            (_, 0) => accent,
            (_, r) if r % 2 == 1 => accent.lerp(Rgba::WHITE, 0.6),
            _ => accent.lerp(Rgba::WHITE, 0.8),
        };
        table = table.child(
            div()
                .flex_1()
                .w_full()
                .bg(color(fill))
                .border_b_1()
                .border_color(if kind == "grid" {
                    rgb(0x808080)
                } else {
                    rgb(0xffffff)
                }),
        );
    }
    if kind == "grid" || kind == "light2" {
        table = table.border_1().border_color(if kind == "grid" {
            rgb(0x808080)
        } else {
            color(accent)
        });
    }
    table
}
impl EditorView {
    fn slides_table_design_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let table = match &self.engine {
            Engine::Slides(e) => e.session.active().and_then(|s| {
                s.selected_shapes().into_iter().find_map(|shape| {
                    if let deckcraft_engine::model::ShapeKind::Table(table) = &shape.kind {
                        Some(table)
                    } else {
                        None
                    }
                })
            }),
            _ => None,
        };
        let mut options = ui::row().gap(scaled(4.));
        for column in [
            [
                (
                    "Header Row",
                    "headerRow",
                    table.is_some_and(|t| t.first_row),
                ),
                ("Total Row", "totalRow", table.is_some_and(|t| t.last_row)),
                (
                    "Banded Rows",
                    "bandedRows",
                    table.is_some_and(|t| t.band_row),
                ),
            ],
            [
                (
                    "First Column",
                    "firstColumn",
                    table.is_some_and(|t| t.first_col),
                ),
                (
                    "Last Column",
                    "lastColumn",
                    table.is_some_and(|t| t.last_col),
                ),
                (
                    "Banded Columns",
                    "bandedColumns",
                    table.is_some_and(|t| t.band_col),
                ),
            ],
        ] {
            let mut controls = ui::column().gap_0();
            for (label, key, on) in column {
                controls = controls.child(
                    button(key, "", p, ButtonVariant::Ghost)
                        .h(scaled(21.))
                        .py_0()
                        .px(scaled(3.))
                        .justify_start()
                        .child(slides_icon(if on { "check" } else { "square" }, p.ink, 13.))
                        .child(div().text_size(scaled(11.)).child(label))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.command("table.options", json!({key:!on}), cx)
                        })),
                );
            }
            options = options.child(controls);
        }
        let scheme = self.slides_format_scheme();
        let styles = deckcraft_engine::model::table::table_styles();
        let mut gallery = ui::row().gap(scaled(2.));
        for (id, label) in styles
            .iter()
            .filter(|(id, _)| id.starts_with("medium2") || id == "none" || id == "grid")
            .take(8)
        {
            let selected = table.is_some_and(|t| t.style == *id);
            let id = id.clone();
            let label = label.clone();
            gallery = gallery.child(
                button(
                    SharedString::from(format!("table-style-{id}")),
                    "",
                    p,
                    ButtonVariant::Ghost,
                )
                .p(scaled(2.))
                .border_1()
                .border_color(if selected { p.accent } else { p.line })
                .child(slide_table_style_preview(&id, &scheme, 48., 40.))
                .tooltip(move |_, cx| ui::tooltip(label.clone(), p, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.command("table.style", json!({"style":id}), cx)
                })),
            );
        }
        gallery = gallery.child(
            button("table-more-styles", "▾", p, ButtonVariant::Ghost)
                .w(scaled(16.))
                .h(scaled(44.))
                .p_0()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.slides_ui.table_styles = true;
                    cx.notify();
                })),
        );
        let action =
            self.slides_format_action("table.cellFill", json!({"color":"accent1"}), "/color");
        ui::row()
            .gap(scaled(8.))
            .child(options)
            .child(gallery)
            .child(
                ui::row()
                    .gap_0()
                    .child(self.slide_button(
                        "table.cellFill",
                        "Shading",
                        "shading",
                        json!({"color":"accent1"}),
                        p,
                        cx,
                    ))
                    .child(
                        button("table-shading-colors", "▾", p, ButtonVariant::Ghost)
                            .w(scaled(18.))
                            .p_0()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_slides_color(action.clone(), Some("No Fill"), cx)
                            })),
                    ),
            )
    }
    fn slides_table_styles(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.slides_ui.table_styles {
            return None;
        }
        let scheme = self.slides_format_scheme();
        let width = (f32::from(window.viewport_size().width) - 32.).clamp(160., 450.);
        let height = (f32::from(window.viewport_size().height) - 220.).max(100.);
        let mut grid = ui::row().flex_wrap().gap(scaled(4.));
        for (id, label) in deckcraft_engine::model::table::table_styles() {
            grid = grid.child(
                button(
                    SharedString::from(format!("table-full-style-{id}")),
                    "",
                    p,
                    ButtonVariant::Ghost,
                )
                .p(scaled(2.))
                .child(slide_table_style_preview(&id, &scheme, 48., 36.))
                .tooltip(move |_, cx| ui::tooltip(label.clone(), p, cx))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.command("table.style", json!({"style":id}), cx);
                    this.slides_ui.table_styles = false;
                    window.focus(&this.writer_focus);
                    cx.notify();
                })),
            );
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.slides_ui.table_styles = false;
                        cx.notify();
                        cx.stop_propagation();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(scaled(152.))
                        .left(px(16.))
                        .w(px(width))
                        .max_h(px(height))
                        .p(scaled(8.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_md()
                        .occlude()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .id("table-style-gallery-scroll")
                                .max_h(px(height) - scaled(16.))
                                .overflow_y_scroll()
                                .child(grid),
                        ),
                )
                .into_any_element(),
        )
    }
    fn slides_table_layout_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let mut row = ui::row().gap(scaled(8.)).child(self.slides_menu_button(
            "Delete",
            "delete-table",
            vec![
                ("Delete Columns".into(), "table.deleteColumn", json!({})),
                ("Delete Rows".into(), "table.deleteRow", json!({})),
                ("Delete Table".into(), "edit.delete", json!({})),
            ],
            p,
            cx,
        ));
        for (label, icon, command) in [
            ("Insert Above", "insert-above", "table.insertRowAbove"),
            ("Insert Below", "insert-below", "table.insertRowBelow"),
            ("Insert Left", "insert-left", "table.insertColumnLeft"),
            ("Insert Right", "insert-right", "table.insertColumnRight"),
            ("Merge Cells", "merge-cells", "table.merge"),
            ("Split Cells", "split-cells", "table.split"),
        ] {
            row = row.child(self.slide_button(command, label, icon, json!({}), p, cx));
        }
        let mut distribute = ui::column().gap_0();
        for (label, command) in [
            ("Distribute Rows", "table.distributeRows"),
            ("Distribute Columns", "table.distributeColumns"),
        ] {
            distribute = distribute.child(
                button(command, label, p, ButtonVariant::Ghost)
                    .h(scaled(24.))
                    .py_0()
                    .text_size(scaled(11.))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.command(command, json!({}), cx)),
                    ),
            );
        }
        let mut align = ui::row().gap_0();
        for (label, icon, command) in [
            ("Align Left", "align-left", "format.alignLeft"),
            ("Center", "align-center", "format.alignCenter"),
            ("Align Right", "align-right", "format.alignRight"),
        ] {
            align = align.child(
                button(command, "", p, ButtonVariant::Ghost)
                    .size(scaled(24.))
                    .p_0()
                    .child(slides_icon(icon, p.ink, 16.))
                    .tooltip(move |_, cx| ui::tooltip(label, p, cx))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.command(command, json!({}), cx)),
                    ),
            );
        }
        let mut anchor = ui::row().gap_0();
        for (label, value) in [("Top", "top"), ("Center", "middle"), ("Bottom", "bottom")] {
            anchor = anchor.child(
                button(value, label, p, ButtonVariant::Ghost)
                    .h(scaled(24.))
                    .py_0()
                    .text_size(scaled(11.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.command("format.anchor", json!({"anchor":value}), cx)
                    })),
            );
        }
        row.child(distribute)
            .child(ui::column().gap_0().child(align).child(anchor))
            .child(self.slides_contextual_arrange(p, cx))
    }
}
