//! The original 48-point icon strip; the inspector remains a separate pane.
use super::*;

impl ImagesView {
    pub(super) fn show_panel(&mut self, panel: ImagePanel, cx: &mut Context<Self>) {
        self.end_slider(cx);
        self.end_curve(cx);
        self.end_mask_range(cx);
        self.end_mask_drag(cx);
        self.masking.cursor = None;
        self.numeric_edit = None;
        self.retouch.history_context = None;
        if panel == ImagePanel::Presets {
            self.presets.open = !self.presets.open;
            if self.editor.session.active().is_some() {
                self.library = false;
            }
            cx.notify();
            return;
        }
        let was_masking = self.right == Some(ImagePanel::Masking);
        self.right = if self.right == Some(panel) {
            None
        } else {
            Some(panel)
        };
        self.tool = match self.right {
            Some(ImagePanel::Crop) => Some("crop"),
            Some(ImagePanel::Remove) => Some(self.retouch.mode),
            Some(ImagePanel::RedEye) => Some("redeye"),
            _ => None,
        };
        if self.editor.session.active().is_some() {
            self.library = false;
        }
        if self.retouch.visualize || was_masking || self.right == Some(ImagePanel::Masking) {
            self.refresh(cx);
        }
        cx.notify();
    }
    fn panel_button(
        &self,
        index: usize,
        label: &'static str,
        icon: &'static str,
        panel: ImagePanel,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        button(
            ("images-tool", index),
            "",
            p,
            if self.right == Some(panel) || (panel == ImagePanel::Presets && self.presets.open) {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            },
        )
        .w(scaled(48.0))
        .h(scaled(40.0))
        .p(scaled(0.0))
        .child(components::icon(icon, p.ink, 20.0))
        .tooltip(move |_, cx| components::tooltip(label, p, cx))
        .on_click(cx.listener(move |this, _, _, cx| this.show_panel(panel, cx)))
    }
    pub(super) fn tool_strip(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let separator = || div().mx(scaled(8.0)).h(px(1.0)).flex_shrink_0().bg(p.line);
        let mut top = components::column()
            .id("image-tools-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap(scaled(6.0))
            .child(
                button("images-toggle-tools", "", p, ButtonVariant::Ghost)
                    .w(scaled(48.0))
                    .h(scaled(40.0))
                    .p(scaled(0.0))
                    .child(components::icon(
                        if self.right.is_some() || self.presets.open {
                            "chevron-right"
                        } else {
                            "chevron-left"
                        },
                        p.ink,
                        20.0,
                    ))
                    .tooltip(move |_, cx| components::tooltip("Show / hide edit tools", p, cx))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.right.is_some() || this.presets.open {
                            this.end_slider(cx);
                            let was_masking = this.right == Some(ImagePanel::Masking);
                            this.right = None;
                            this.presets.open = false;
                            this.tool = None;
                            if this.retouch.visualize || was_masking {
                                this.refresh(cx);
                            }
                            cx.notify();
                        } else {
                            this.show_panel(ImagePanel::Edit, cx);
                        }
                    })),
            )
            .child(separator());
        for (index, (label, icon, panel)) in [
            ("Presets (Shift+P)", "sparkles", ImagePanel::Presets),
            ("Edit (E)", "sliders-horizontal", ImagePanel::Edit),
            ("Crop & Rotate (C)", "crop", ImagePanel::Crop),
            ("Remove (H)", "eraser", ImagePanel::Remove),
            ("Masking (M)", "circle", ImagePanel::Masking),
            ("Red Eye", "eye", ImagePanel::RedEye),
            ("Versions (Shift+V)", "layers", ImagePanel::Versions),
            ("History & Activity", "clock", ImagePanel::History),
        ]
        .into_iter()
        .enumerate()
        {
            top = top.child(self.panel_button(index, label, icon, panel, p, cx));
            if matches!(panel, ImagePanel::Edit | ImagePanel::RedEye) {
                top = top.child(separator());
            }
        }
        components::column()
            .w(scaled(48.0))
            .h_full()
            .flex_shrink_0()
            .bg(p.surface)
            .border_l_1()
            .border_color(p.line)
            .gap(scaled(6.0))
            .py(scaled(8.0))
            .child(top)
            .child(
                components::column()
                    .flex_shrink_0()
                    .gap(scaled(6.0))
                    .child(self.panel_button(8, "Keywords (K)", "tag", ImagePanel::Keywords, p, cx))
                    .child(self.panel_button(9, "Info (I)", "info", ImagePanel::Info, p, cx)),
            )
    }
}
