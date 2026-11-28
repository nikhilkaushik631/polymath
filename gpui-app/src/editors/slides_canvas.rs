//! Original Slides panes and canvas, backed by the retained Deckcraft session.
use super::*;
use crate::components as ui;
use deckcraft_engine::{Mods, PointerEvent, PointerKind};
use std::collections::HashMap;
include!("slides_ribbon.rs");
include!("slides_dialogs.rs");
include!("slides_review.rs");
include!("slides_animation_controls.rs");
include!("slides_transition_tiles.rs");
include!("slides_insert.rs");
include!("slides_insert_dialogs.rs");
include!("slides_gallery.rs");
include!("slides_layouts.rs");
include!("slides_export.rs");
include!("slides_selection_pane.rs");
include!("slides_view_modes.rs");
include!("slides_home_controls.rs");
include!("slides_format_controls.rs");
include!("slides_background.rs");
include!("slides_gradient.rs");
include!("slides_shape_format.rs");
include!("slides_drawing.rs");
include!("slides_master_ribbon.rs");
include!("slides_contextual.rs");
include!("slides_context_menu.rs");
include!("slides_table_ribbon.rs");
include!("slides_data_dialogs.rs");
include!("slides_playback_ribbon.rs");
include!("slides_media_controls.rs");
include!("slides_gif.rs");
include!("slides_thumbnails.rs");
include!("slides_design_ideas.rs");
#[path = "slides_fill.rs"]
mod slides_fill;
#[path = "slides_icons.rs"]
mod slides_icons;
#[path = "slides_show.rs"]
mod slides_show;
actions!(
    slides_native,
    [
        SlidesEscape,
        SlidesTab,
        SlidesBackTab,
        SlidesPresent,
        SlidesPresentCurrent
    ]
);

fn slides_icon(name: &str, ink: Hsla, edge: f32) -> AnyElement {
    let name = match name {
        "pen-tool" => "pen",
        "mouse-pointer-2" => "select",
        "chart-bar" => "chart",
        "type" => "text-box",
        other => other,
    };
    if slides_icons::Icon::from_name(name).is_some() {
        slides_icons::icon(name, ink, edge)
    } else {
        ui::icon(SharedString::from(name.to_owned()), ink, edge).into_any_element()
    }
}
pub(super) struct SlidesUi {
    pub(super) view: SlidesViewState,
    media: std::rc::Rc<std::cell::RefCell<slides_media_host::MediaHost>>,
    media_slide: Option<(u64, usize)>,
    media_polling: bool,
    pub(super) gif: SlideGifPlayback,
    media_hover: Option<deckcraft_engine::model::ShapeId>,
    media_stage_origin: Point<Pixels>,
    media_seek: Option<(deckcraft_engine::model::ShapeId, Bounds<Pixels>, f64)>,
    visible: bool,
    thumbnails: HashMap<usize, Arc<RenderImage>>,
    thumb_pane: SlideThumbnailPane,
    snapshot: Option<Arc<deckcraft_engine::model::Presentation>>,
    thumbnail_busy: bool,
    thumbnail_px: u32,
    visible_thumbnails: std::ops::Range<usize>,
    notes: Entity<TextInput>,
    notes_slide: Option<usize>,
    notes_dirty: bool,
    _notes_subscriptions: Vec<Subscription>,
    menu: Option<SlideMenu>,
    context_menu: Option<SlideContextMenu>,
    export: Option<SlideExportDraft>,
    layouts: Option<SlideLayouts>,
    layout_busy: bool,
    gallery: Option<bool>,
    gallery_change: bool,
    gallery_crop: bool,
    table_picker: bool,
    table_styles: bool,
    table_hover: (usize, usize),
    dialog: Option<SlideDialog>,
    show: Option<Entity<slides_show::SlideShow>>,
    show_subscription: Option<Subscription>,
    presenter_enabled: bool,
    show_notes: bool,
    show_comments: bool,
    show_animation: bool,
    show_selection: bool,
    format: SlideFormatState,
    design_ideas: SlideDesignIdeas,
    selection_list: ListState,
    pane_width: f32,
    pane_drag: Option<(f32, f32)>,
    animation_list: ListState,
    comments_list: ListState,
    replies: HashMap<(deckcraft_engine::model::SlideId, usize), SlideReply>,
    show_thumbnails: bool,
}
impl SlidesUi {
    pub(super) fn new(dark: bool, cx: &mut Context<EditorView>) -> Self {
        cx.bind_keys([
            KeyBinding::new("cmd-w", crate::shell::CloseTab, Some("PolymathSlides")),
            KeyBinding::new("escape", SlidesEscape, Some("PolymathSlideDialog")),
            KeyBinding::new("escape", SlidesEscape, Some("PolymathSlideColor")),
            KeyBinding::new("f5", SlidesPresent, Some("PolymathSlides")),
            KeyBinding::new("shift-f5", SlidesPresentCurrent, Some("PolymathSlides")),
            KeyBinding::new(
                "escape",
                SlidesEscape,
                Some("PolymathSlides && !PolymathTextInput"),
            ),
            KeyBinding::new(
                "tab",
                SlidesTab,
                Some("PolymathSlides && !PolymathTextInput"),
            ),
            KeyBinding::new(
                "shift-tab",
                SlidesBackTab,
                Some("PolymathSlides && !PolymathTextInput"),
            ),
        ]);
        let notes = cx.new(|cx| {
            let mut input = TextInput::new("", dark, cx);
            input.set_multiline(true, cx);
            input.set_placeholder("Click to add notes", cx);
            input
        });
        let subscriptions = vec![
            cx.subscribe(&notes, |this, _, _: &crate::editors::input::Changed, cx| {
                this.slides_ui.notes_dirty = true;
                cx.notify();
            }),
            cx.subscribe(&notes, |this, _, _: &crate::editors::input::Blurred, cx| {
                this.flush_slides_notes(cx);
            }),
        ];
        Self {
            view: SlidesViewState::default(),
            media: std::rc::Rc::new(std::cell::RefCell::new(slides_media_host::MediaHost::new(
                Some(crate::media::audio_output()),
            ))),
            media_slide: None,
            media_polling: false,
            gif: SlideGifPlayback::default(),
            media_hover: None,
            media_stage_origin: Point::default(),
            media_seek: None,
            visible: true,
            thumbnails: HashMap::new(),
            thumb_pane: SlideThumbnailPane::default(),
            snapshot: None,
            thumbnail_busy: false,
            thumbnail_px: 240,
            visible_thumbnails: 0..8,
            notes,
            notes_slide: None,
            notes_dirty: false,
            _notes_subscriptions: subscriptions,
            menu: None,
            context_menu: None,
            export: None,
            layouts: None,
            layout_busy: false,
            gallery: None,
            gallery_change: false,
            gallery_crop: false,
            table_picker: false,
            table_styles: false,
            table_hover: (0, 0),
            dialog: None,
            show: None,
            show_subscription: None,
            presenter_enabled: true,
            show_notes: false,
            show_comments: false,
            show_animation: false,
            show_selection: false,
            format: SlideFormatState::default(),
            design_ideas: SlideDesignIdeas::default(),
            selection_list: ListState::new(0, ListAlignment::Top, px(300.)),
            pane_width: 220.,
            pane_drag: None,
            animation_list: ListState::new(0, ListAlignment::Top, px(200.)),
            comments_list: ListState::new(0, ListAlignment::Top, px(200.)),
            replies: HashMap::new(),
            show_thumbnails: false,
        }
    }
    pub(super) fn dirty(&self) -> bool {
        self.notes_dirty || self.view.dirty()
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<EditorView>) {
        self.view.set_dark(dark, cx);
        self.notes.update(cx, |v, cx| {
            v.set_dark(dark && self.view.mode != SlidesViewMode::NotesPage, cx)
        });
        for draft in self.replies.values() {
            draft.input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        for field in self.format.fields.values() {
            field.input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some(popup) = &self.format.color {
            popup.hex.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some((input, _, _)) = &self.format.alt {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some(dialog) = &self.dialog {
            if let Some(paragraph) = &dialog.paragraph {
                for input in &paragraph.fields {
                    input.update(cx, |v, cx| v.set_dark(dark, cx));
                }
            }
            for input in [&dialog.name, &dialog.slides]
                .into_iter()
                .chain(dialog.trim.iter())
                .chain(
                    dialog
                        .chart
                        .iter()
                        .flat_map(|chart| chart.cells.iter().flatten()),
                )
            {
                input.update(cx, |v, cx| v.set_dark(dark, cx));
            }
        }
    }
}
impl EditorView {
    pub fn inspect_presentation(&self, cx: &App) -> Value {
        self.slides_ui
            .show
            .as_ref()
            .map(|show| show.read(cx).inspect())
            .unwrap_or(Value::Null)
    }
    pub fn presenting_slides(&self, cx: &App) -> bool {
        self.slides_ui
            .show
            .as_ref()
            .is_some_and(|show| show.read(cx).fullscreen())
    }
    pub fn end_slides_show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(show) = self.slides_ui.show.take() {
            show.update(cx, |show, cx| show.close(window, cx));
            cx.notify();
        }
    }
    fn start_slides_show(
        &mut self,
        current: bool,
        reading: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.flush_slides_view(cx) || !self.flush_slides_notes(cx) {
            return;
        }
        let Engine::Slides(editor) = &self.engine else {
            return;
        };
        let Some(state) = editor.session.active() else {
            return;
        };
        let doc = state.doc.clone();
        let index = current.then_some(state.selection.slide);
        let reading = reading || doc.show.show_type == "browsed";
        self.slides_ui
            .media
            .borrow_mut()
            .stop_owned(slides_media_host::Owner::Editor);
        let media = self.slides_ui.media.clone();
        let gif_paused = editor.session.gif_paused.clone();
        let show = cx.new(|cx| {
            slides_show::SlideShow::new(doc, index, reading, media, gif_paused, window, cx)
        });
        self.slides_ui.show_subscription = Some(cx.subscribe_in(
            &show,
            window,
            |this, _, event: &slides_show::Closed, window, cx| {
                this.slides_ui.show = None;
                if let Engine::Slides(editor) = &mut this.engine {
                    editor.session.gif_paused = event.gif_paused.clone();
                }
                this.slides_ui.gif.key.clear();
                for (index, seconds) in &event.timings {
                    this.command(
                        "transition.timing",
                        json!({"index":index,"after":(seconds*1000.).round() as u64}),
                        cx,
                    );
                }
                this.command("slide.go", json!({"index":event.slide}), cx);
                window.focus(&this.writer_focus);
                cx.notify();
            },
        ));
        if self.slides_ui.presenter_enabled && !reading {
            show.update(cx, |show, cx| {
                show.open_presenter(window.window_handle(), cx)
            });
        }
        self.slides_ui.show = Some(show);
        self.slides_ui.menu = None;
        cx.notify();
    }

    fn rehearse_slides(&mut self, current: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.start_slides_show(current, false, window, cx);
        if let Some(show) = &self.slides_ui.show {
            show.update(cx, |show, cx| show.rehearse(cx));
        }
    }
    fn show_start_button(
        &self,
        id: &'static str,
        label: &'static str,
        icon: &'static str,
        p: Palette,
    ) -> Stateful<Div> {
        button(id, "", p, ButtonVariant::Ghost)
            .h(scaled(62.))
            .flex_col()
            .gap(scaled(5.))
            .px(scaled(6.))
            .w(scaled(86.))
            .child(slides_icons::icon(icon, p.ink, 26.))
            .child(
                div()
                    .w_full()
                    .text_center()
                    .whitespace_normal()
                    .line_height(scaled(12.))
                    .text_size(scaled(10.5))
                    .child(label),
            )
    }
    fn disabled_slide_button(
        &self,
        label: &'static str,
        icon: &'static str,
        p: Palette,
    ) -> Stateful<Div> {
        let tooltip = match label {
            "Cameo" => Some("Camera capture is not available yet"),
            "Record" => Some("Recording narration needs audio capture (coming soon)"),
            "Thesaurus" => Some("Thesaurus (coming soon)"),
            "Translate" => Some("Translation needs a language model (not bundled)"),
            "Handout Master" => Some("Handout Master (coming soon)"),
            "Notes Master" => Some("Notes Master (coming soon)"),
            "Screenshot" => Some("Screenshot (not available yet)"),
            "Remove Background" => Some("Remove Background (coming soon)"),
            _ => None,
        };
        ui::disabled_button("", p)
            .id(SharedString::from(format!("slides-disabled-{icon}")))
            .when_some(tooltip, |button, text| {
                button.tooltip(move |_, cx| ui::tooltip(text, p, cx))
            })
            .bg(p.surface)
            .w(scaled(86.))
            .h(scaled(62.))
            .px(scaled(6.))
            .flex_col()
            .gap(scaled(5.))
            .child(slides_icons::icon(icon, p.muted, 26.))
            .child(
                div()
                    .w_full()
                    .text_center()
                    .whitespace_normal()
                    .line_height(scaled(12.))
                    .text_size(scaled(10.5))
                    .child(label),
            )
    }
    pub(super) fn flush_slides_notes(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.slides_ui.notes_dirty {
            return true;
        }
        let Some(index) = self.slides_ui.notes_slide else {
            return true;
        };
        let text = self.slides_ui.notes.read(cx).text().to_owned();
        let Engine::Slides(editor) = &mut self.engine else {
            return true;
        };
        match editor.command("slide.notes", json!({"index":index,"text":text})) {
            Ok(_) => {
                self.slides_ui.notes_dirty = false;
                cx.notify();
                true
            }
            Err(error) => {
                self.status = error;
                cx.notify();
                false
            }
        }
    }
    fn slide_text_overlay(
        &self,
    ) -> (
        Vec<[deckcraft_engine::geom::Point; 4]>,
        Option<[deckcraft_engine::geom::Point; 2]>,
    ) {
        let empty = (Vec::new(), None);
        let Engine::Slides(e) = &self.engine else {
            return empty;
        };
        let Some(state) = e.session.active() else {
            return empty;
        };
        let Some(text) = state.selection.text.as_ref() else {
            return empty;
        };
        if text.notes || text.cell.is_some() {
            return empty;
        }
        let Some(shape) = state.shape(text.shape) else {
            return empty;
        };
        let Some(layout) = deckcraft_engine::cmd::text::layout_for(state, text) else {
            return empty;
        };
        let transform = deckcraft_engine::cmd::xfrm_of(&state.doc, &state.selection, shape);
        let rect =
            deckcraft_engine::render::shape_geometry(shape, transform.w, transform.h).text_rect;
        let matrix =
            deckcraft_engine::render::text_transform(transform.affine(), rect, layout.rotation);
        let mut anchor = layout.hit(deckcraft_engine::geom::Point::new(0.0, 0.0));
        anchor.para = text.anchor.0;
        anchor.ch = text.anchor.1;
        let mut caret = anchor;
        caret.para = text.caret.0;
        caret.ch = text.caret.1;
        let boxes = layout
            .selection_rects(anchor, caret)
            .into_iter()
            .map(|r| {
                [
                    deckcraft_engine::geom::Point::new(r.x0, r.y0),
                    deckcraft_engine::geom::Point::new(r.x1, r.y0),
                    deckcraft_engine::geom::Point::new(r.x1, r.y1),
                    deckcraft_engine::geom::Point::new(r.x0, r.y1),
                ]
                .map(|point| matrix * point)
            })
            .collect();
        let line = if text.is_range() {
            None
        } else {
            layout.caret(caret).map(|(x, top, bottom)| {
                [
                    matrix * deckcraft_engine::geom::Point::new(x, top),
                    matrix * deckcraft_engine::geom::Point::new(x, bottom),
                ]
            })
        };
        (boxes, line)
    }
    fn slide_thumbnails(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.slides_ui.thumbnail_busy {
            return;
        }
        let Engine::Slides(e) = &self.engine else {
            return;
        };
        let Some(state) = e.session.active() else {
            return;
        };
        let doc = state.doc.clone();
        let points = if self.slides_ui.view.mode == SlidesViewMode::Sorter {
            200. * self.slides_ui.view.sorter_zoom
        } else {
            self.slides_ui.thumb_pane.width - 40.
        };
        let width = (f32::from(scaled(points)) * window.scale_factor())
            .ceil()
            .clamp(240., 1024.) as u32;
        let visible = self.slides_ui.visible_thumbnails.clone();
        let start = visible.start.min(doc.slides.len());
        let end = visible
            .end
            .max(start + 1)
            .min(start + 40)
            .min(doc.slides.len());
        let same = self
            .slides_ui
            .snapshot
            .as_ref()
            .is_some_and(|old| Arc::ptr_eq(old, &doc))
            && self.slides_ui.thumbnail_px == width;
        if same && (start..end).all(|index| self.slides_ui.thumbnails.contains_key(&index)) {
            return;
        }
        if !same {
            self.slides_ui.thumbnails.clear();
        }
        self.slides_ui.thumbnail_busy = true;
        self.slides_ui.thumbnail_px = width;
        let snapshot = doc.clone();
        let task = cx.background_executor().spawn(async move {
            let mut images = HashMap::new();
            for index in start..end {
                let (png, _, _) = deckcraft_engine::cmd::file::render_png(
                    &doc,
                    index,
                    (width as f64 / doc.slide_size.width.max(1.0)).min(3.0),
                    true,
                );
                if let Ok(image) = image::load_from_memory(&png) {
                    let mut pixels = image.into_rgba8();
                    for pixel in pixels.pixels_mut() {
                        pixel.0.swap(0, 2);
                    }
                    images.insert(
                        index,
                        Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
                    );
                }
            }
            images
        });
        cx.spawn(async move |this, cx| {
            let images = task.await;
            let _ = this.update(cx, |this, cx| {
                this.slides_ui.thumbnail_busy = false;
                if let Engine::Slides(e) = &this.engine {
                    if e.session
                        .active()
                        .is_some_and(|s| Arc::ptr_eq(&s.doc, &snapshot))
                    {
                        this.slides_ui.snapshot = Some(snapshot);
                        this.slides_ui.thumbnails.extend(images);
                        if this.slides_ui.thumbnails.len() > 40 {
                            let visible = this.slides_ui.visible_thumbnails.clone();
                            this.slides_ui.thumbnails.retain(|index, _| {
                                *index >= visible.start.saturating_sub(12)
                                    && *index < visible.end.saturating_add(12)
                            });
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn slide_pointer(
        &mut self,
        kind: PointerKind,
        position: Point<Pixels>,
        modifiers: gpui::Modifiers,
        cx: &mut Context<Self>,
    ) {
        let bounds = self.slides_bounds;
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            return;
        }
        let Engine::Slides(e) = &mut self.engine else {
            return;
        };
        let Some(state) = e.session.active() else {
            return;
        };
        let scale = f64::from(f32::from(bounds.size.width)) / state.doc.slide_size.width.max(1.0);
        let event = PointerEvent {
            kind,
            x: f64::from(f32::from(position.x - bounds.left())) / scale,
            y: f64::from(f32::from(position.y - bounds.top())) / scale,
            mods: Mods {
                shift: modifiers.shift,
                alt: modifiers.alt,
                cmd: modifiers.platform || modifiers.control,
            },
            tol: 4.0 / scale,
        };
        self.status = e
            .session
            .pointer(event)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        self.shape = e
            .session
            .active()
            .and_then(|d| d.selection.shapes.first().map(|id| u64::from(id.0)));
        self.focus_revision = self.focus_revision.saturating_add(1);
        if kind != PointerKind::Move {
            self.refresh_input(cx);
            self.render_document(cx);
        }
        cx.notify();
    }
    fn slide_key(&mut self, key: &str, mods: Mods, cx: &mut Context<Self>) -> bool {
        let Engine::Slides(e) = &mut self.engine else {
            return false;
        };
        match e.session.key(key, mods) {
            Ok(value) if value["handled"].as_bool() == Some(true) => {
                self.shape = e
                    .session
                    .active()
                    .and_then(|d| d.selection.shapes.first().map(|id| u64::from(id.0)));
                self.focus_revision = self.focus_revision.saturating_add(1);
                self.refresh_input(cx);
                self.render_document(cx);
                cx.notify();
                true
            }
            Err(error) => {
                self.status = error.to_string();
                cx.notify();
                true
            }
            _ => false,
        }
    }
    fn slide_action(&mut self, id: &'static str, params: Value, cx: &mut Context<Self>) {
        if id == "edit.copy" || id == "edit.cut" {
            if let Ok(value) = self.execute(id, params, cx) {
                if let Some(text) = value["text"].as_str() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
                }
            }
        } else if matches!(id, "edit.paste" | "edit.pasteText") {
            let text = cx.read_from_clipboard().and_then(|c| c.text());
            let mut params = params;
            if let Some(text) = text {
                if let Some(object) = params.as_object_mut() {
                    object.insert("text".to_owned(), Value::String(text));
                }
            }
            self.command(id, params, cx);
        } else {
            self.command(id, params, cx);
        }
    }
    fn slide_button(
        &self,
        id: &'static str,
        label: &'static str,
        icon: &'static str,
        params: Value,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        button(id, "", p, ButtonVariant::Ghost)
            .h(scaled(53.0))
            .px(scaled(8.0))
            .flex_col()
            .gap(scaled(4.0))
            .child(slides_icons::icon(
                match id {
                    "slide.new" => "new-slide",
                    "slide.duplicate" => "duplicate-slide",
                    "slide.delete" => "delete-slide",
                    "slide.hide" => "hide-slide",
                    "edit.paste" => "paste",
                    "edit.cut" => "cut",
                    "edit.copy" => "copy",
                    "shape.insert" => "shapes",
                    "insert.textBox" => "text-box",
                    "insert.wordArt" => "word-art",
                    "insert.chart" => "chart",
                    _ => icon,
                },
                p.ink,
                20.0,
            ))
            .child(div().text_size(scaled(10.5)).child(label))
            .on_click(cx.listener(move |this, _, _, cx| this.slide_action(id, params.clone(), cx)))
    }
    pub(super) fn render_slides(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(show) = &self.slides_ui.show {
            return div().size_full().child(show.clone()).into_any_element();
        }
        self.start_slides_gif_clock(cx);
        let p = Palette::new(self.dark, WorkspaceAccent::Slides);
        self.slide_thumbnails(window, cx);
        let (doc, selection, title) = match &self.engine {
            Engine::Slides(e) => match e.session.active() {
                Some(d) => (d.doc.clone(), d.selection.clone(), d.title().to_owned()),
                None => return div().into_any_element(),
            },
            _ => return div().into_any_element(),
        };
        if self.slides_ui.notes_slide != Some(selection.slide) && self.flush_slides_notes(cx) {
            self.slides_ui.notes_slide = Some(selection.slide);
            self.slides_ui
                .notes
                .update(cx, |input, _| input.clear_history());
            let text = doc
                .slides
                .get(selection.slide)
                .map(|s| s.notes_text())
                .unwrap_or_default();
            self.slides_ui
                .notes
                .update(cx, |v, cx| v.set_text(&text, cx));
        }
        if !self.slides_ui.notes_dirty && !self.slides_ui.notes.focus_handle(cx).is_focused(window)
        {
            let notes = doc
                .slides
                .get(selection.slide)
                .map(|s| s.notes_text())
                .unwrap_or_default();
            self.slides_ui
                .notes
                .update(cx, |v, cx| v.set_text(&notes, cx));
        }
        let titlebar = ui::row()
            .h(scaled(38.0))
            .px(scaled(10.0))
            .bg(p.surface)
            .child(self.slides_file_button(p, cx))
            .child(
                button("slides-save", "Save As…", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|v, _, _, cx| v.save_as(cx))),
            )
            .child(
                button("slides-undo", "Undo", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|v, _, _, cx| v.command("edit.undo", json!({}), cx))),
            )
            .child(
                button("slides-redo", "Redo", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|v, _, _, cx| v.command("edit.redo", json!({}), cx))),
            )
            .child(
                div()
                    .flex_1()
                    .text_center()
                    .overflow_hidden()
                    .child(format!(
                        "{title}{}",
                        if self.dirty() { " — Edited" } else { "" }
                    )),
            );
        let tabs = [
            "Home",
            "Insert",
            "Draw",
            "Design",
            "Transitions",
            "Animations",
            "Slide Show",
            "Record",
            "Review",
            "View",
        ];
        let mut tabrow = ui::row().gap_0();
        for (index, label) in tabs.into_iter().enumerate() {
            tabrow = tabrow.child(
                button(("slides-tab", index), label, p, ButtonVariant::Ghost)
                    .rounded_none()
                    .h(scaled(28.0))
                    .text_size(scaled(11.0))
                    .when(self.slides_tab == index, |v| {
                        v.border_b_2().border_color(p.accent)
                    })
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.slides_tab = index;
                        cx.notify();
                    })),
            );
        }
        let master = selection.target != deckcraft_engine::Target::Slides;
        if master {
            tabrow = tabrow.child(
                button("slides-tab-master", "Slide Master", p, ButtonVariant::Ghost)
                    .rounded_none()
                    .h(scaled(28.))
                    .text_size(scaled(11.))
                    .when(self.slides_tab == 10, |b| {
                        b.border_b_2().border_color(p.accent)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_tab = 10;
                        cx.notify();
                    })),
            );
        } else if self.slides_tab == 10 {
            self.slides_tab = 9;
        }
        let contextual = self.slides_contextual_tabs();
        if self.slides_tab >= 11
            && !contextual
                .iter()
                .any(|(index, _)| *index == self.slides_tab)
        {
            self.slides_tab = 0;
        }
        for (index, label) in contextual {
            tabrow = tabrow.child(
                button(
                    ("slides-context-tab", index),
                    label,
                    p,
                    ButtonVariant::Ghost,
                )
                .rounded_none()
                .h(scaled(28.))
                .text_size(scaled(11.))
                .when(self.slides_tab == index, |b| {
                    b.border_b_2().border_color(p.accent)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.slides_tab = index;
                    cx.notify();
                })),
            );
        }
        let mut ribbon = ui::row()
            .items_start()
            .gap(scaled(8.0))
            .h(scaled(92.0))
            .px(scaled(12.0))
            .py(scaled(7.0));
        let groups: Vec<(&str, Vec<(&'static str, &'static str, &'static str, Value)>)> =
            match self.slides_tab {
                0 => vec![
                    (
                        "Clipboard",
                        vec![
                            ("edit.paste", "Paste", "clipboard-paste", json!({})),
                            ("edit.cut", "Cut", "scissors", json!({})),
                            ("edit.copy", "Copy", "copy", json!({})),
                        ],
                    ),
                    (
                        "Slides",
                        vec![
                            ("slide.new", "New Slide", "file-plus", json!({})),
                            ("slide.duplicate", "Duplicate", "copy", json!({})),
                            ("slide.delete", "Delete", "trash-2", json!({})),
                        ],
                    ),
                    (
                        "Font",
                        vec![
                            ("format.bold", "Bold", "bold", json!({})),
                            ("format.italic", "Italic", "italic", json!({})),
                            ("format.underline", "Underline", "underline", json!({})),
                        ],
                    ),
                    (
                        "Paragraph",
                        vec![
                            ("format.alignLeft", "Left", "align-left", json!({})),
                            ("format.alignCenter", "Center", "align-center", json!({})),
                            ("format.alignRight", "Right", "align-right", json!({})),
                        ],
                    ),
                    (
                        "Drawing",
                        vec![
                            (
                                "shape.insert",
                                "Rectangle",
                                "square",
                                json!({"preset":"rect","rect":[72,72,160,80]}),
                            ),
                            ("insert.textBox", "Text Box", "type", json!({})),
                        ],
                    ),
                ],
                _ => Vec::new(),
            };
        for (index, (label, actions)) in groups.into_iter().enumerate() {
            if self.slides_tab == 0 && label == "Clipboard" {
                ribbon = ribbon.child(self.slides_clipboard_group(p, cx));
                continue;
            }
            if self.slides_tab == 0 && label == "Paragraph" {
                ribbon = ribbon.child(self.slides_paragraph_group(p, cx));
                continue;
            }
            if self.slides_tab == 0 && label == "Slides" {
                ribbon = ribbon.child(self.slides_home_group(p, cx));
                continue;
            }
            if self.slides_tab == 0 && label == "Font" {
                ribbon = ribbon.child(self.slides_font_group(p, cx));
                continue;
            }
            let mut controls = ui::row().gap(scaled(2.0));
            for (id, label, icon, params) in actions {
                if id == "shape.insert" {
                    controls = controls.child(self.slides_gallery_button(false, p, cx));
                    continue;
                }
                if id == "insert.table" {
                    controls = controls.child(
                        self.show_start_button("slides-insert-table", "Table", "table", p)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.slides_ui.table_picker = true;
                                this.slides_ui.table_hover = (0, 0);
                                cx.notify();
                            })),
                    );
                    continue;
                }
                controls = controls.child(
                    div()
                        .id(SharedString::from(format!("slide-control-{index}-{label}")))
                        .child(self.slide_button(id, label, icon, params, p, cx)),
                );
            }
            if label == "Drawing" {
                ribbon = ribbon.child(
                    ui::row()
                        .flex_shrink_0()
                        .pr(scaled(12.))
                        .border_r_1()
                        .border_color(p.line)
                        .child(
                            self.show_start_button("slides-home-picture", "Picture", "picture", p)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.slides_insert_file("insert.picture", cx)
                                })),
                        ),
                );
                controls = controls
                    .child(self.slides_arrange_button(p, cx))
                    .child(self.slides_drawing_controls(p, cx));
            }
            ribbon = ribbon.child(
                ui::column()
                    .flex_shrink_0()
                    .gap(scaled(5.0))
                    .pr(scaled(12.0))
                    .border_r_1()
                    .border_color(p.line)
                    .child(controls)
                    .child(
                        div()
                            .text_center()
                            .text_size(scaled(10.0))
                            .text_color(p.muted)
                            .child(label.to_owned()),
                    ),
            );
        }
        if self.slides_tab == 1 {
            ribbon = ribbon.child(self.slides_insert_ribbon(p, cx));
        }
        if self.slides_tab == 2 {
            ribbon = ribbon.child(self.slides_draw_ribbon(p, cx));
        }
        if self.slides_tab == 3 {
            ribbon = ribbon.child(self.slides_design_ribbon(p, cx));
        }
        if self.slides_tab == 4 {
            ribbon = ribbon.child(self.slides_transitions_ribbon(p, cx));
        }
        if self.slides_tab == 5 {
            ribbon = ribbon.child(self.slides_animations_ribbon(p, cx));
        }
        if self.slides_tab == 6 || self.slides_tab == 7 {
            let record = self.slides_tab == 7;
            let mut start = ui::row().gap(scaled(2.));
            for (id, label, icon, current) in [
                (
                    "slides-show-start",
                    if record {
                        "From Beginning"
                    } else {
                        "Play from Start"
                    },
                    "play-from-start",
                    false,
                ),
                (
                    "slides-show-current",
                    if record {
                        "From Current Slide"
                    } else {
                        "Play from Current Slide"
                    },
                    "play-from-current",
                    true,
                ),
            ] {
                start = start.child(self.show_start_button(id, label, icon, p).on_click(
                    cx.listener(move |this, _, window, cx| {
                        if record {
                            this.rehearse_slides(current, window, cx);
                        } else {
                            this.start_slides_show(current, false, window, cx);
                        }
                    }),
                ));
            }
            if record {
                ribbon = ribbon
                    .child(self.disabled_slide_button("Cameo", "cameo", p))
                    .child(start);
            } else {
                start = start
                    .child(
                        self.show_start_button(
                            "slides-presenter",
                            "Presenter View",
                            "presenter-view",
                            p,
                        )
                        .when(self.slides_ui.presenter_enabled, |button| {
                            button.bg(p.accent.opacity(0.12))
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.slides_ui.presenter_enabled = !this.slides_ui.presenter_enabled;
                            cx.notify();
                        })),
                    )
                    .child(
                        self.show_start_button(
                            "slides-custom-show",
                            "Custom Show",
                            "custom-show",
                            p,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_slide_dialog(SlideDialogKind::Custom, window, cx)
                        })),
                    );
                let hidden = doc
                    .slides
                    .get(selection.slide)
                    .is_some_and(|slide| slide.hidden);
                let setup = ui::row()
                    .gap(scaled(2.))
                    .pl(scaled(8.))
                    .border_l_1()
                    .border_color(p.line)
                    .child(
                        self.show_start_button(
                            "slides-setup-show",
                            "Set Up Slide Show",
                            "set-up-show",
                            p,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_slide_dialog(SlideDialogKind::Setup, window, cx)
                        })),
                    )
                    .child(
                        self.show_start_button("slides-hide", "Hide Slide", "hide-slide", p)
                            .when(hidden, |button| button.bg(p.accent.opacity(0.12)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.slide_action("slide.hide", json!({}), cx)
                            })),
                    );
                let rehearsal = ui::row()
                    .gap(scaled(2.))
                    .pl(scaled(8.))
                    .border_l_1()
                    .border_color(p.line)
                    .child(
                        self.show_start_button(
                            "slides-rehearse",
                            "Rehearse Timings",
                            "rehearse-timings",
                            p,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.rehearse_slides(false, window, cx)
                        })),
                    )
                    .child(self.disabled_slide_button("Record", "record", p));
                let mut options = ui::column()
                    .gap(scaled(3.))
                    .pl(scaled(8.))
                    .border_l_1()
                    .border_color(p.line);
                for (id, label, on, params) in [
                    (
                        "show-timings",
                        "Use Timings",
                        doc.show.use_timings,
                        json!({"useTimings":!doc.show.use_timings}),
                    ),
                    (
                        "show-narration",
                        "Play Narrations",
                        !doc.show.without_narration,
                        json!({"noNarration":!doc.show.without_narration}),
                    ),
                ] {
                    options = options.child(
                        button(id, "", p, ButtonVariant::Ghost)
                            .h(scaled(25.))
                            .justify_start()
                            .child(slides_icon(if on { "check" } else { "square" }, p.ink, 14.))
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.slide_action("show.setup", params.clone(), cx)
                            })),
                    );
                }
                // Original egui renders this checkbox but does not persist changes to it.
                // Keep that base control and behavior; changing the setting is a later task.
                options = options.child(
                    button("show-media-controls", "", p, ButtonVariant::Ghost)
                        .h(scaled(25.))
                        .justify_start()
                        .child(slides_icon(
                            if doc.show.show_media_controls {
                                "check"
                            } else {
                                "square"
                            },
                            p.ink,
                            14.,
                        ))
                        .child("Show Media Controls")
                        .on_click(cx.listener(|_, _, _, cx| cx.notify())),
                );
                ribbon = ribbon
                    .child(start)
                    .child(setup)
                    .child(rehearsal)
                    .child(options);
            }
        }
        if self.slides_tab == 0 {
            ribbon = ribbon.child(self.slides_design_ideas_button(p, cx));
        }
        if self.slides_tab == 8 {
            ribbon = ribbon.child(self.slides_review_ribbon(p, cx));
        }
        if self.slides_tab == 9 {
            ribbon = ribbon.child(self.slides_view_ribbon(p, cx));
        }
        if self.slides_tab == 10 {
            ribbon = ribbon.child(self.slides_master_ribbon(p, cx));
        }
        if self.slides_tab == 11 {
            ribbon = ribbon.child(self.slides_shape_ribbon(p, window, cx));
        }
        if self.slides_tab == 12 {
            ribbon = ribbon.child(self.slides_picture_ribbon(p, window, cx));
        }
        if self.slides_tab == 13 {
            ribbon = ribbon.child(self.slides_table_design_ribbon(p, cx));
        }
        if self.slides_tab == 14 {
            ribbon = ribbon.child(self.slides_table_layout_ribbon(p, cx));
        }
        if self.slides_tab == 15 {
            ribbon = ribbon.child(self.slides_chart_ribbon(p, cx));
        }
        if self.slides_tab == 16 {
            ribbon = ribbon.child(self.slides_playback_ribbon(p, cx));
        }
        let special_body = self.slides_special_body(&doc, selection.slide, p, window, cx);
        let hide_thumbnails = self.slides_view_hide_thumbnails();
        let in_master = selection.target != deckcraft_engine::Target::Slides;
        let mut body = ui::row().flex_1().min_h_0().gap_0().items_start();
        if let Some(outline) = self.slides_outline_pane(&doc, p, cx) {
            body = body.child(outline);
        }
        if in_master && self.slides_ui.show_thumbnails {
            if let Some(master) = self.slides_master_pane(p, cx) {
                body = body.child(master);
            }
        }
        if self.slides_ui.show_thumbnails && !hide_thumbnails && !in_master {
            body =
                body.child(self.slides_thumbnail_pane(doc.clone(), selection.slide, p, window, cx));
        }
        if !self.slides_ui.show_thumbnails && !hide_thumbnails {
            let rail_owner = cx.weak_entity();
            body = body.child(
                div()
                    .relative()
                    .w(scaled(32.0))
                    .h_full()
                    .flex_shrink_0()
                    .bg(p.surface)
                    .border_r_1()
                    .border_color(p.line)
                    .child(
                        canvas(
                            move |bounds, window, cx| {
                                let _ = rail_owner.update(cx, |this, _| {
                                    this.slides_ui.thumb_pane.bounds = bounds;
                                    this.slides_ui.thumb_pane.viewport_height =
                                        f32::from(window.viewport_size().height);
                                });
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        button("slides-expand-thumbnails", "", p, ButtonVariant::Ghost)
                            .w(scaled(30.0))
                            .h(scaled(30.0))
                            .p_0()
                            .child(slides_icon("chevron-right", p.muted, 18.0))
                            .tooltip(move |_, cx| ui::tooltip("Show slide thumbnails", p, cx))
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.slides_ui.show_thumbnails = true;
                                cx.notify();
                            })),
                    ),
            );
        }
        let image = self.preview.clone();
        let media_frames = self.slides_media_frames();
        let zoom = self.slides_view_scale();
        let guide_options = self.slides_guide_options();
        let slide_size = doc.slide_size;
        let owner = cx.weak_entity();
        let entity = cx.entity();
        let focus = self.writer_focus.clone();
        let selected = match &self.engine {
            Engine::Slides(editor) => editor
                .session
                .active()
                .map(|state| {
                    state
                        .selected_shapes()
                        .into_iter()
                        .map(|shape| deckcraft_engine::cmd::xfrm_of(&doc, &selection, shape))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let (text_boxes, caret_line) = self.slide_text_overlay();
        let canvas_focused = self.writer_focus.is_focused(window);
        let slide_width = doc.slide_size.width.max(1.0) as f32;
        let media_bar = self.slides_media_bar(p, window, cx);
        let gif_buttons = self.slides_gif_buttons(window, cx);
        let stage = div()
            .id("slides-canvas")
            .relative()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .p(scaled(28.0))
            .bg(p.canvas)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, window, cx| {
                    window.focus(&v.writer_focus);
                    v.slides_drag = Some(e.position);
                    v.slide_pointer(
                        if e.click_count >= 2 {
                            PointerKind::DoubleClick
                        } else {
                            PointerKind::Down
                        },
                        e.position,
                        e.modifiers,
                        cx,
                    );
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.writer_focus);
                    this.open_slides_context_menu(event.position, cx);
                    cx.stop_propagation();
                }),
            )
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                if e.dragging() && v.slides_drag.is_some() {
                    v.slide_pointer(PointerKind::Drag, e.position, e.modifiers, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, e: &MouseUpEvent, _, cx| {
                    if v.slides_drag.take().is_some() {
                        v.slide_pointer(PointerKind::Up, e.position, e.modifiers, cx);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|v, e: &MouseUpEvent, _, cx| {
                    if v.slides_drag.take().is_some() {
                        v.slide_pointer(PointerKind::Up, e.position, e.modifiers, cx);
                    }
                }),
            )
            .child(
                canvas(
                    move |bounds, _, cx| {
                        if let Some(image) = image.clone() {
                            let fit = slides_fit(
                                bounds,
                                image.size(0),
                                slide_size.width,
                                slide_size.height,
                                zoom,
                            );
                            let next_zoom = f32::from(fit.size.width)
                                / f32::from(scaled(slide_size.width as f32));
                            let changed = owner
                                .update(cx, |v, _| {
                                    let moved = v.slides_bounds != fit;
                                    v.slides_ui.media_stage_origin =
                                        bounds.origin - point(scaled(28.), scaled(28.));
                                    v.slides_bounds = fit;
                                    moved || (v.slides_zoom - next_zoom).abs() > 0.0001
                                })
                                .unwrap_or(false);
                            if changed {
                                let owner = owner.clone();
                                cx.defer(move |cx| {
                                    let _ = owner.update(cx, |v, cx| {
                                        v.slides_zoom = next_zoom;
                                        cx.notify();
                                    });
                                });
                            }
                            Some((fit, image))
                        } else {
                            None
                        }
                    },
                    move |bounds, prepared, window, cx| {
                        if let Some((fit, image)) = prepared {
                            window.handle_input(
                                &focus,
                                ElementInputHandler::new(fit, entity.clone()),
                                cx,
                            );
                            let _ = window.paint_image(fit, Default::default(), image, 0, false);
                            slides_paint_media_frames(&media_frames, fit, slide_size.width, window);
                            slides_paint_guides(
                                guide_options,
                                fit,
                                bounds,
                                slide_width,
                                p,
                                window,
                                cx,
                            );
                            let scale = f32::from(fit.size.width) / slide_width;
                            for corners in text_boxes {
                                let mut path = PathBuilder::fill();
                                for (index, q) in corners.into_iter().enumerate() {
                                    let q = fit.origin
                                        + point(px(q.x as f32 * scale), px(q.y as f32 * scale));
                                    if index == 0 {
                                        path.move_to(q);
                                    } else {
                                        path.line_to(q);
                                    }
                                }
                                path.close();
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, p.accent.opacity(0.22));
                                }
                            }
                            if canvas_focused {
                                if let Some(line) = caret_line {
                                    let mut path = PathBuilder::stroke(px(1.5));
                                    path.move_to(
                                        fit.origin
                                            + point(
                                                px(line[0].x as f32 * scale),
                                                px(line[0].y as f32 * scale),
                                            ),
                                    );
                                    path.line_to(
                                        fit.origin
                                            + point(
                                                px(line[1].x as f32 * scale),
                                                px(line[1].y as f32 * scale),
                                            ),
                                    );
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, gpui::black());
                                    }
                                }
                            }
                            for transform in selected {
                                let (handles, rotate) =
                                    deckcraft_engine::tools::box_handles(&transform);
                                let corners =
                                    [handles[0], handles[2], handles[4], handles[6], handles[0]];
                                let mut path = PathBuilder::stroke(px(1.0));
                                for (i, q) in corners.into_iter().enumerate() {
                                    let q = fit.origin
                                        + point(px(q.x as f32 * scale), px(q.y as f32 * scale));
                                    if i == 0 {
                                        path.move_to(q)
                                    } else {
                                        path.line_to(q)
                                    }
                                }
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, p.accent);
                                }
                                for q in handles.into_iter().chain([rotate]) {
                                    let center = fit.origin
                                        + point(px(q.x as f32 * scale), px(q.y as f32 * scale));
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            center - point(px(3.0), px(3.0)),
                                            size(px(6.0), px(6.0)),
                                        ),
                                        p.accent,
                                    ));
                                }
                            }
                        }
                    },
                )
                .size_full(),
            )
            .children(media_bar)
            .children(gif_buttons);
        let mut center = ui::column()
            .flex_1()
            .h_full()
            .min_h_0()
            .gap_0()
            .child(stage);
        if self.slides_ui.show_notes {
            center = center.child(
                div()
                    .h(scaled(64.0))
                    .flex_shrink_0()
                    .px(scaled(8.0))
                    .py(scaled(6.0))
                    .border_t_1()
                    .border_color(p.line)
                    .child(self.slides_ui.notes.clone()),
            );
        }
        body = body.child(center);
        if self.slides_ui.format.pane.is_some() {
            body = body.child(self.slides_format_pane(p, window, cx));
        } else if self.slides_ui.show_selection {
            body = body.child(self.slides_selection_pane(p, cx));
        } else if self.slides_ui.show_animation {
            body = body.child(self.slides_animation_pane(p, cx));
        } else if self.slides_ui.show_comments {
            body = body.child(self.slides_comments(p, cx));
        }
        div()
            .relative()
            .key_context("PolymathEditor PolymathSlides")
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.update_slides_media_hover(event.position, cx);
                if this.slides_ui.media_seek.is_some() {
                    this.seek_slides_media(event.position, cx);
                    cx.stop_propagation();
                }
                if this.slides_ui.format.drag.is_some() {
                    this.move_slides_format_slider(event.position, cx);
                    cx.stop_propagation();
                }
                if let Some((start, width)) = this.slides_ui.pane_drag {
                    this.slides_ui.pane_width = (width
                        + (start - f32::from(event.position.x)) / f32::from(scaled(1.)))
                    .clamp(200., 520.);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.slides_ui.media_seek = None;
                    this.finish_slides_format_slider(cx);
                    if this.slides_ui.pane_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.slides_ui.media_seek = None;
                    this.finish_slides_format_slider(cx);
                    if this.slides_ui.pane_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &SlidesPresent, window, cx| {
                this.start_slides_show(false, false, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SlidesPresentCurrent, window, cx| {
                this.start_slides_show(true, false, window, cx)
            }))
            .track_focus(&self.writer_focus)
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .bg(p.surface)
            .text_color(p.ink)
            .on_action(
                cx.listener(|v, _: &EditorUndo, _, cx| v.command("edit.undo", json!({}), cx)),
            )
            .on_action(
                cx.listener(|v, _: &EditorRedo, _, cx| v.command("edit.redo", json!({}), cx)),
            )
            .on_action(cx.listener(|v, _: &SlidesEscape, window, cx| {
                if v.slides_ui.context_menu.take().is_some() {
                    cx.notify();
                    return;
                }
                if v.slides_ui.format.quick_styles {
                    v.slides_ui.format.quick_styles = false;
                    cx.notify();
                    return;
                }
                if v.slides_ui.format.color.take().is_some()
                    || v.slides_ui.format.drag.take().is_some()
                {
                    cx.notify();
                    return;
                }
                if v.slides_ui.layouts.take().is_some() {
                    cx.notify();
                    return;
                }
                if v.slides_ui.view.zoom_menu {
                    v.slides_ui.view.zoom_menu = false;
                    cx.notify();
                    return;
                }
                if v.slides_ui.table_styles {
                    v.slides_ui.table_styles = false;
                    cx.notify();
                    return;
                }
                if v.slides_ui.gallery.take().is_some() {
                    cx.notify();
                    return;
                }
                if v.slides_ui.table_picker {
                    v.slides_ui.table_picker = false;
                    cx.notify();
                    return;
                }
                if v.slides_ui.dialog.is_some() {
                    v.close_slide_dialog(window, cx);
                    return;
                }
                if v.slides_ui.menu.take().is_some() {
                    window.focus(&v.writer_focus);
                    cx.notify();
                    return;
                }
                v.slide_key("Escape", Mods::default(), cx);
            }))
            .on_action(cx.listener(|v, _: &SlidesTab, window, cx| {
                if v.writer_focus.is_focused(window) {
                    v.slide_key("Tab", Mods::default(), cx);
                } else {
                    window.focus_next();
                }
            }))
            .on_action(cx.listener(|v, _: &SlidesBackTab, window, cx| {
                if v.writer_focus.is_focused(window) {
                    v.slide_key(
                        "Tab",
                        Mods {
                            shift: true,
                            ..Default::default()
                        },
                        cx,
                    );
                } else {
                    window.focus_prev();
                }
            }))
            .on_action(cx.listener(|v, _: &EditorSave, _, cx| v.save(cx)))
            .on_action(cx.listener(|v, _: &EditorSaveAs, _, cx| v.save_as(cx)))
            .on_key_down(cx.listener(|v, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && v.slides_ui.menu.take().is_some() {
                    window.focus(&v.writer_focus);
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                if v.slides_ui.dialog.is_some() {
                    return;
                }
                if !v.writer_focus.is_focused(window) {
                    return;
                }
                if v.slides_view_key(event, window, cx) {
                    cx.stop_propagation();
                    return;
                }
                let mods = event.keystroke.modifiers;
                let key = event.keystroke.key.as_str();
                // File shortcuts belong to the retained app shell. The engine's
                // file.close removes its document immediately without a dirty prompt.
                if (mods.platform || mods.control) && !mods.alt {
                    let command = match (key, mods.shift) {
                        ("n", false) => Some("app.newPresentation"),
                        ("o", false) => Some("app.openPresentation"),
                        ("w", false) => Some("app.closePresentation"),
                        ("s", false) => Some("app.savePresentation"),
                        ("s", true) => Some("app.savePresentationAs"),
                        _ => None,
                    };
                    if let Some(command) = command {
                        v.slides_file_action(command, window, cx);
                        cx.stop_propagation();
                        return;
                    }
                }
                if (mods.platform || mods.control) && matches!(key, "c" | "x" | "v") {
                    v.slide_action(
                        match key {
                            "c" => "edit.copy",
                            "x" => "edit.cut",
                            _ => "edit.paste",
                        },
                        json!({}),
                        cx,
                    );
                    cx.stop_propagation();
                    return;
                }
                if v.slide_key(
                    key,
                    Mods {
                        cmd: mods.platform || mods.control,
                        shift: mods.shift,
                        alt: mods.alt,
                    },
                    cx,
                ) {
                    cx.stop_propagation();
                }
            }))
            .child(titlebar)
            .child(
                div()
                    .id("slides-tabs-scroll")
                    .flex()
                    .overflow_x_scroll()
                    .flex_shrink_0()
                    .child(tabrow.flex_shrink_0()),
            )
            .child(
                div()
                    .id("slides-ribbon-scroll")
                    .flex()
                    .overflow_x_scroll()
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(p.line)
                    .child(ribbon.flex_shrink_0()),
            )
            .child(special_body.unwrap_or_else(|| body.into_any_element()))
            .child(
                ui::row()
                    .h(scaled(26.0))
                    .px(scaled(12.0))
                    .child(ui::caption(
                        format!("Slide {} of {}", selection.slide + 1, doc.slides.len()),
                        p,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .child(ui::caption(self.status.clone(), p).truncate()),
                    )
                    .child(self.slides_view_status(p, cx))
                    .child(
                        button("slides-zoom-out", "−", p, ButtonVariant::Ghost)
                            .h(scaled(24.0))
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.step_slides_zoom(false, cx);
                            })),
                    )
                    .child(ui::caption(format!("{:.0}%", self.slides_zoom * 100.0), p))
                    .child(
                        button("slides-zoom-in", "+", p, ButtonVariant::Ghost)
                            .h(scaled(24.0))
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.step_slides_zoom(true, cx);
                            })),
                    ),
            )
            .children(self.slides_zoom_popup(p, cx))
            .children(self.slides_menu(p, window, cx))
            .children(self.slides_table_picker(p, window, cx))
            .children(self.slides_gallery(p, window, cx))
            .children(self.slides_table_styles(p, window, cx))
            .children(self.slides_layout_picker(p, window, cx))
            .children(self.slides_quick_styles(p, window, cx))
            .children(self.slides_color_popup(p, window, cx))
            .children(self.slides_context_menu(p, window, cx))
            .children(self.slides_dialog(p, window, cx))
            .children(self.slides_export_dialog(p, window, cx))
            .into_any_element()
    }
}
