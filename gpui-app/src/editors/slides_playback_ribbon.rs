// Original Playback contextual controls from Slides ui-egui/ribbon.rs.
impl EditorView {
    fn slides_playback_ribbon(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let (media, playing) = match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .map(|s| {
                    let media = s.selected_shapes().into_iter().find_map(|shape| {
                        if let deckcraft_engine::model::ShapeKind::Media(media) = &shape.kind {
                            Some(media)
                        } else {
                            None
                        }
                    });
                    let playing = s
                        .selection
                        .shapes
                        .first()
                        .and_then(|id| e.session.media_status.get(id))
                        .is_some_and(|status| status.state == "playing");
                    (media, playing)
                })
                .unwrap_or_default(),
            _ => Default::default(),
        };
        let mut row = ui::row()
            .gap(scaled(8.))
            .child(self.slide_button(
                "media.toggle",
                if playing { "Pause" } else { "Play" },
                if playing { "pause" } else { "play" },
                json!({}),
                p,
                cx,
            ))
            .child(self.slide_dialog_button("Trim", "trim-media", SlideDialogKind::Trim, p, cx));
        for column in [
            [
                (
                    "Start Automatically",
                    "autoplay",
                    media.is_some_and(|m| m.autoplay),
                ),
                (
                    "Play Across Slides",
                    "acrossSlides",
                    media.is_some_and(|m| m.play_across_slides),
                ),
                (
                    "Loop until Stopped",
                    "loop",
                    media.is_some_and(|m| m.loop_play),
                ),
            ],
            [
                (
                    "Hide During Show",
                    "hide",
                    media.is_some_and(|m| m.hide_while_not_playing),
                ),
                (
                    "Rewind after Playing",
                    "rewind",
                    media.is_some_and(|m| m.rewind),
                ),
                (
                    "Play Full Screen",
                    "fullScreen",
                    media.is_some_and(|m| m.full_screen),
                ),
            ],
        ] {
            let mut options = ui::column().gap_0();
            for (label, key, on) in column {
                options = options.child(
                    button(key, "", p, ButtonVariant::Ghost)
                        .h(scaled(21.))
                        .py_0()
                        .px(scaled(3.))
                        .justify_start()
                        .child(slides_icon(if on { "check" } else { "square" }, p.ink, 13.))
                        .child(div().text_size(scaled(11.)).child(label))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.command("media.options", json!({key:!on}), cx)
                        })),
                );
            }
            row = row.child(options);
        }
        row.child(
            self.slides_menu_button(
                "Volume",
                "volume",
                [("Low", 0.25), ("Medium", 0.5), ("High", 1.), ("Mute", 0.)]
                    .into_iter()
                    .map(|(label, value)| {
                        (label.to_owned(), "media.options", json!({"volume":value}))
                    })
                    .collect(),
                p,
                cx,
            ),
        )
    }
}
