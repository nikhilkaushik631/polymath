// Original Slide Master contextual ribbon, ui-egui/ribbon.rs.
// Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
impl EditorView {
    fn slides_master_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let edit = ui::row()
            .child(self.slide_button(
                "master.insertLayout",
                "Insert Layout",
                "new-slide",
                json!({}),
                p,
                cx,
            ))
            .child(self.slide_button(
                "master.deleteLayout",
                "Delete",
                "delete-slide",
                json!({}),
                p,
                cx,
            ))
            .child(
                self.show_start_button("slides-rename-layout", "Rename", "layout", p)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_slide_dialog(SlideDialogKind::RenameLayout, window, cx);
                    })),
            );
        let placeholders = [
            ("Content", "content"),
            ("Text", "text"),
            ("Picture", "picture"),
            ("Chart", "chart"),
            ("Table", "table"),
            ("Media", "media"),
        ]
        .into_iter()
        .map(|(label, kind)| {
            (
                label.into(),
                "master.insertPlaceholder",
                json!({"kind":kind}),
            )
        })
        .collect();
        let themes = deckcraft_engine::model::theme::builtin_themes()
            .into_iter()
            .map(|theme| {
                (
                    theme.name.clone(),
                    "design.theme",
                    json!({"name":theme.name}),
                )
            })
            .collect();
        let divider = || div().w(px(1.)).h(scaled(66.)).bg(p.line);
        ui::row()
            .gap(scaled(8.))
            .child(edit)
            .child(divider())
            .child(self.slides_menu_button("Insert Placeholder", "table", placeholders, p, cx))
            .child(divider())
            .child(self.slides_menu_button("Themes", "themes", themes, p, cx))
            .child(
                self.show_start_button(
                    "slides-master-background",
                    "Background Styles",
                    "format-background",
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_slides_background(cx))),
            )
            .child(divider())
            .child(
                self.show_start_button("slides-close-master", "Close Master View", "close", p)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.flush_slides_view(cx) && this.flush_slides_notes(cx) {
                            this.command("view.closeMaster", json!({}), cx);
                            this.slides_tab = 9;
                        }
                    })),
            )
    }
}
