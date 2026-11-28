//! Native form for the original Images export settings.
use super::*;
use lightcraft_engine::export::*;

impl ImagesView {
    pub(super) fn export_dialog_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.export_dialog.as_mut()?;
        if dialog.needs_focus {
            dialog.needs_focus = false;
            window.focus(&dialog.focus);
            for input in dialog.fields.values() {
                dialog.subscriptions.push(cx.subscribe_in(
                    input,
                    window,
                    |this, _, _: &crate::editors::input::Submitted, window, cx| {
                        if this.export_dialog.is_some() {
                            this.start_export(window, cx);
                        }
                    },
                ));
            }
        }
        let focus = dialog.focus.clone();
        let o = dialog.options.clone();
        let resize = dialog.resize;
        let full_size = dialog.full_size;
        let graphic = dialog.graphic;
        let error = dialog.error.clone();
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let mut form = components::column().gap(scaled(10.));
        let mut presets = components::row()
            .flex_wrap()
            .gap(scaled(4.))
            .child(div().w(scaled(124.)).child("Preset"));
        for (index, (preset, builtin)) in self
            .editor
            .session
            .all_export_presets()
            .into_iter()
            .enumerate()
        {
            let name = preset.name.clone();
            presets = presets.child(
                button(
                    ("image-export-preset", index),
                    preset.name,
                    p,
                    ButtonVariant::Ghost,
                )
                .h(scaled(28.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(dialog) = &mut this.export_dialog {
                        match ExportOptions::from_params(&preset.params) {
                            Ok(options) => dialog.set_options(options, cx),
                            Err(error) => dialog.error = error.to_string(),
                        }
                    }
                    cx.notify();
                })),
            );
            if !builtin {
                presets = presets.child(
                    button(
                        ("image-export-delete-preset", index),
                        "×",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.delete_export_preset(&name, cx)),
                    ),
                );
            }
        }
        form = form.child(presets).child(self.export_choice(
            "File type",
            &[
                (ExportFormat::Jpeg, "JPEG"),
                (ExportFormat::Png, "PNG"),
                (ExportFormat::Tiff, "TIFF"),
                (ExportFormat::Psd, "PSD"),
                (ExportFormat::Webp, "WebP"),
                (ExportFormat::Avif, "AVIF"),
                (ExportFormat::Jxl, "JPEG XL"),
                (ExportFormat::Dng, "DNG"),
                (ExportFormat::RenderedDng, "Rendered DNG"),
                (ExportFormat::Original, "Original + XMP"),
            ],
            o.format,
            |d, v| {
                d.options.format = v;
                d.options.bit_depth = None;
            },
            p,
            cx,
        ));
        if o.format.is_rendered() {
            form = form.child(self.export_choice(
                "Color space",
                &[
                    (OutputSpace::Srgb, "sRGB"),
                    (OutputSpace::DisplayP3, "Display P3"),
                    (OutputSpace::AdobeRgb, "Adobe RGB"),
                    (OutputSpace::ProPhoto, "ProPhoto RGB"),
                    (OutputSpace::Rec2020, "Rec. 2020"),
                ],
                o.color_space,
                |d, v| d.options.color_space = v,
                p,
                cx,
            ));
            let depths: Vec<_> = ExportOptions::bit_depths(o.format)
                .iter()
                .map(|(depth, label)| (Some(*depth), *label))
                .collect();
            form = form.child(self.export_choice(
                "Bit depth",
                &depths,
                Some(o.bit_depth.unwrap_or(if o.format == ExportFormat::Tiff {
                    16
                } else {
                    8
                })),
                |d, v| d.options.bit_depth = v,
                p,
                cx,
            ));
            form = form.child(self.export_check(
                "image-export-hdr",
                "HDR output",
                o.hdr,
                |d, v| d.options.hdr = v,
                p,
                cx,
            ));
            if o.hdr && o.format == ExportFormat::Avif {
                form = form.child(self.export_choice(
                    "HDR curve",
                    &[(HdrCurve::Pq, "PQ"), (HdrCurve::Hlg, "HLG")],
                    o.hdr_transfer,
                    |d, v| d.options.hdr_transfer = v,
                    p,
                    cx,
                ));
            }
            if o.format == ExportFormat::Jxl {
                form = form
                    .child(self.export_check(
                        "image-export-lossless",
                        "Lossless",
                        o.jxl_lossless,
                        |d, v| d.options.jxl_lossless = v,
                        p,
                        cx,
                    ))
                    .child(self.export_choice(
                        "Encoding",
                        &[(JxlEffort::Fast, "Fast"), (JxlEffort::Normal, "Normal")],
                        o.jxl_effort,
                        |d, v| d.options.jxl_effort = v,
                        p,
                        cx,
                    ))
                    .child(self.export_check(
                        "image-export-progressive",
                        "Progressive",
                        o.jxl_progressive,
                        |d, v| d.options.jxl_progressive = v,
                        p,
                        cx,
                    ));
            }
            if matches!(o.format, ExportFormat::Jpeg | ExportFormat::Avif)
                || (o.format == ExportFormat::Jxl && !o.jxl_lossless)
            {
                form = form.child(self.export_field("quality", "Quality", p));
            }
            if o.format == ExportFormat::Jpeg {
                form = form.child(self.export_field("limitKb", "Limit file size (KB)", p));
            }
            form = form.child(self.export_check(
                "image-export-full",
                "Full size",
                full_size,
                |d, v| d.full_size = v,
                p,
                cx,
            ));
            if !full_size {
                form = form
                    .child(self.export_choice(
                        "Resize",
                        &[
                            (ResizeMode::LongEdge, "Long edge"),
                            (ResizeMode::ShortEdge, "Short edge"),
                            (ResizeMode::Width, "Width"),
                            (ResizeMode::Height, "Height"),
                            (ResizeMode::Dimensions, "Dimensions"),
                            (ResizeMode::Megapixels, "Megapixels"),
                            (ResizeMode::Percent, "Percent"),
                        ],
                        resize.mode,
                        |d, v| d.resize.mode = v,
                        p,
                        cx,
                    ))
                    .child(self.export_field(
                        "size",
                        match resize.mode {
                            ResizeMode::Megapixels => "Megapixels",
                            ResizeMode::Percent => "Percent",
                            _ => "Pixels",
                        },
                        p,
                    ));
                if resize.mode == ResizeMode::Dimensions {
                    form = form.child(self.export_field("height", "Height", p));
                }
                form = form.child(self.export_check(
                    "image-export-no-enlarge",
                    "Don't enlarge",
                    resize.dont_enlarge,
                    |d, v| d.resize.dont_enlarge = v,
                    p,
                    cx,
                ));
            }
            form = form
                .child(self.export_field("ppi", "Resolution (ppi)", p))
                .child(self.export_choice(
                    "Sharpen for",
                    &[
                        (SharpenFor::None, "None"),
                        (SharpenFor::Screen, "Screen"),
                        (SharpenFor::Matte, "Matte paper"),
                        (SharpenFor::Glossy, "Glossy paper"),
                    ],
                    o.sharpen,
                    |d, v| d.options.sharpen = v,
                    p,
                    cx,
                ));
            if o.sharpen != SharpenFor::None {
                form = form.child(self.export_choice(
                    "Amount",
                    &[
                        (SharpenAmount::Low, "Low"),
                        (SharpenAmount::Standard, "Standard"),
                        (SharpenAmount::High, "High"),
                    ],
                    o.sharpen_amount,
                    |d, v| d.options.sharpen_amount = v,
                    p,
                    cx,
                ));
            }
            if o.format == ExportFormat::Tiff {
                form = form.child(self.export_choice(
                    "Compression",
                    &[
                        (TiffCompression::None, "None"),
                        (TiffCompression::Lzw, "LZW"),
                        (TiffCompression::Deflate, "ZIP"),
                    ],
                    o.tiff_compression,
                    |d, v| d.options.tiff_compression = v,
                    p,
                    cx,
                ));
            }
        }
        if o.format == ExportFormat::Dng {
            form = form.child(self.export_choice(
                "DNG compression",
                &[
                    (DngCompression::Lossless, "Lossless"),
                    (DngCompression::Deflate, "ZIP"),
                    (DngCompression::Uncompressed, "Uncompressed"),
                ],
                o.dng_compression,
                |d, v| d.options.dng_compression = v,
                p,
                cx,
            ));
        }
        form = form
            .child(self.export_choice(
                "Metadata",
                &[
                    (MetadataPolicy::All, "All"),
                    (MetadataPolicy::AllExceptCamera, "All except camera"),
                    (MetadataPolicy::Copyright, "Copyright only"),
                    (MetadataPolicy::None, "None"),
                ],
                o.metadata,
                |d, v| d.options.metadata = v,
                p,
                cx,
            ))
            .child(self.export_check(
                "image-export-location",
                "Remove location information",
                o.remove_location,
                |d, v| d.options.remove_location = v,
                p,
                cx,
            ));
        if o.format.is_rendered() {
            form = form.child(self.export_check(
                "image-export-watermark",
                "Watermark",
                o.watermark.is_some(),
                |d, v| d.options.watermark = v.then(Watermark::default),
                p,
                cx,
            ));
            if let Some(watermark) = &o.watermark {
                form = form.child(self.export_watermark(watermark, graphic, p, cx));
            }
        }
        form = form
            .child(self.export_field("naming", "File naming", p))
            .child(
                div()
                    .text_size(scaled(11.))
                    .text_color(p.muted)
                    .child("Tokens: {name}, {seq}, {date}, {folder}, {camera}, {rating}"),
            )
            .child(self.export_field("start", "Start number", p))
            .child(
                components::row()
                    .gap(scaled(6.))
                    .child(div().flex_1().min_w_0().child(self.export_field(
                        "folder",
                        "Export to",
                        p,
                    )))
                    .child(
                        button(
                            "image-export-folder",
                            "Choose…",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.choose_export_folder(cx))),
                    ),
            )
            .child(self.export_field("subfolder", "Put in subfolder", p))
            .child(self.export_choice(
                "Existing files",
                &[
                    (Conflict::Unique, "Choose a new name"),
                    (Conflict::Overwrite, "Overwrite"),
                    (Conflict::Skip, "Skip"),
                ],
                o.conflict,
                |d, v| d.options.conflict = v,
                p,
                cx,
            ));
        if cfg!(target_os = "macos") {
            form = form.child(self.export_check(
                "image-export-photos",
                "Add to Apple Photos",
                o.add_to_photos,
                |d, v| d.options.add_to_photos = v,
                p,
                cx,
            ));
            if o.add_to_photos {
                form = form.child(self.export_field("photosAlbum", "Photos album", p));
            }
        }
        form = form.child(
            components::row()
                .gap(scaled(6.))
                .child(div().flex_1().min_w_0().child(self.export_field(
                    "presetName",
                    "Save preset",
                    p,
                )))
                .child(
                    button(
                        "image-export-save-preset",
                        "Save preset",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.save_export_preset(cx))),
                ),
        );
        if !error.is_empty() {
            form = form.child(div().text_color(p.ink).child(error));
        }
        let width = (f32::from(window.viewport_size().width) - f32::from(scaled(48.)))
            .clamp(240., f32::from(scaled(680.)));
        let height = (f32::from(window.viewport_size().height) - f32::from(scaled(110.))).max(160.);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.2))
                .key_context("ImagesExportDialog")
                .tab_group()
                .track_focus(&focus)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => this.close_export_dialog(window, cx),
                        "enter" => this.start_export(window, cx),
                        _ => return,
                    };
                    cx.stop_propagation();
                }))
                .child(
                    components::column()
                        .w(px(width))
                        .max_h(px(height))
                        .min_h_0()
                        .p(scaled(16.))
                        .gap(scaled(12.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_lg()
                        .child(div().text_size(scaled(18.)).child("Export"))
                        .child(
                            div()
                                .id("image-export-scroll")
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(form),
                        )
                        .child(
                            components::row()
                                .flex_shrink_0()
                                .justify_end()
                                .gap(scaled(8.))
                                .child(
                                    button(
                                        "image-export-cancel",
                                        "Cancel",
                                        p,
                                        ButtonVariant::Secondary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.close_export_dialog(window, cx),
                                    )),
                                )
                                .child(
                                    button(
                                        "image-export-start",
                                        "Export",
                                        p,
                                        ButtonVariant::Primary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.start_export(window, cx),
                                    )),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
    fn export_watermark(
        &self,
        w: &Watermark,
        graphic: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut form =
            components::column()
                .gap(scaled(8.))
                .pl(scaled(12.))
                .child(self.export_choice(
                    "Watermark type",
                    &[(false, "Text"), (true, "Graphic")],
                    graphic,
                    |d, v| d.graphic = v,
                    p,
                    cx,
                ));
        if graphic {
            form = form
                .child(
                    components::row()
                        .gap(scaled(6.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(self.export_field("graphic", "Graphic", p)),
                        )
                        .child(
                            button(
                                "image-watermark-file",
                                "Choose…",
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(
                                cx.listener(|this, _, _, cx| this.choose_watermark_graphic(cx)),
                            ),
                        ),
                )
                .child(self.export_field("watermarkWidth", "Width (%)", p));
        } else {
            form = form
                .child(self.export_field("watermark", "Text", p))
                .child(self.export_field("watermarkSize", "Size (%)", p))
                .child(self.export_check(
                    "image-watermark-vertical",
                    "Vertical text",
                    w.vertical,
                    |d, v| {
                        if let Some(w) = &mut d.options.watermark {
                            w.vertical = v
                        }
                    },
                    p,
                    cx,
                ))
                .child(self.export_choice(
                    "Text color",
                    &[([255, 255, 255], "White"), ([0, 0, 0], "Black")],
                    w.color,
                    |d, v| {
                        if let Some(w) = &mut d.options.watermark {
                            w.color = v
                        }
                    },
                    p,
                    cx,
                ));
        }
        form.child(self.export_choice(
            "Anchor",
            &[
                (Anchor::TopLeft, "↖"),
                (Anchor::Top, "↑"),
                (Anchor::TopRight, "↗"),
                (Anchor::Left, "←"),
                (Anchor::Center, "●"),
                (Anchor::Right, "→"),
                (Anchor::BottomLeft, "↙"),
                (Anchor::Bottom, "↓"),
                (Anchor::BottomRight, "↘"),
            ],
            w.anchor,
            |d, v| {
                if let Some(w) = &mut d.options.watermark {
                    w.anchor = v
                }
            },
            p,
            cx,
        ))
        .child(self.export_choice(
            "Rotation",
            &[(0, "0°"), (90, "90°"), (180, "180°"), (270, "270°")],
            w.rotation,
            |d, v| {
                if let Some(w) = &mut d.options.watermark {
                    w.rotation = v
                }
            },
            p,
            cx,
        ))
        .child(self.export_field("watermarkOpacity", "Opacity (%)", p))
        .child(self.export_field("watermarkInsetX", "Horizontal inset (%)", p))
        .child(self.export_field("watermarkInsetY", "Vertical inset (%)", p))
        .child(self.export_check(
            "image-watermark-shadow",
            "Drop shadow",
            w.shadow,
            |d, v| {
                if let Some(w) = &mut d.options.watermark {
                    w.shadow = v
                }
            },
            p,
            cx,
        ))
    }
}
