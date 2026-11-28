//! Local, read-only reflowed EPUB reader. No webview, scripts or network access.
use egui::{
    RichText,
    text::{LayoutJob, TextFormat},
};
use std::{collections::HashMap, path::Path, sync::mpsc};

pub use crate::epub_document::is_epub;
use crate::epub_document::{Block, Book, Page, archive, load_book, load_page};
enum Loaded {
    Book(Book, Page),
    Chapter(usize, Page),
}
pub struct EpubView {
    pub path: String,
    book: Option<Book>,
    page: Page,
    chapter: usize,
    pending: Option<mpsc::Receiver<Result<Loaded, String>>>,
    error: String,
    text_size: f32,
    touch_select: bool,
    selected_text: String,
    paper_layout: Option<BookLayout>,
    phone_view_open: bool,
    zoom: f32,
    pub fullscreen: bool,
    restore_fullscreen: bool,
    restore_contents: bool,
    viewport_height: f32,
    contents: bool,
    jump: Option<usize>,
    anchor: String,
    textures: HashMap<usize, egui::TextureHandle>,
    scroll_y: f32,
    scroll_max: f32,
    toc_scroll_y: f32,
    toc_ids: Vec<egui::Id>,
    focus_page: bool,
    compact_contents_id: Option<egui::Id>,
    keyboard_focus: &'static str,
}
impl EpubView {
    pub fn open(path: &Path, ctx: &egui::Context) -> Result<Self, String> {
        if !path.is_file() || !is_epub(path) {
            return Err("Choose an existing EPUB book.".into());
        }
        let (tx, rx) = mpsc::channel();
        let file = path.to_path_buf();
        let wake = ctx.clone();
        std::thread::Builder::new()
            .name("Polymath EPUB".into())
            .spawn(move || {
                let _ = tx.send(load_book(&file).map(|(b, p)| Loaded::Book(b, p)));
                wake.request_repaint();
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            path: path.to_string_lossy().into_owned(),
            book: None,
            page: Page::default(),
            chapter: 0,
            pending: Some(rx),
            error: String::new(),
            text_size: 18.0,
            touch_select: false,
            selected_text: String::new(),
            paper_layout: None,
            phone_view_open: false,
            zoom: 1.0,
            fullscreen: false,
            restore_fullscreen: false,
            restore_contents: true,
            viewport_height: 0.0,
            contents: !crate::mobile::enabled(ctx),
            jump: None,
            anchor: String::new(),
            textures: HashMap::new(),
            scroll_y: 0.0,
            scroll_max: 0.0,
            toc_scroll_y: 0.0,
            toc_ids: Vec::new(),
            focus_page: false,
            compact_contents_id: None,
            keyboard_focus: "controls",
        })
    }
    /// Read only the loaded chapter, preserving paragraph boundaries and source files.
    pub(crate) fn speech_text(&self) -> Option<String> {
        if self.pending.is_some() || !self.error.is_empty() {
            return None;
        }
        let text = self
            .page
            .blocks
            .iter()
            .filter_map(|block| match block {
                Block::Text { spans, .. } => Some(
                    spans
                        .iter()
                        .map(|span| span.text.as_str())
                        .collect::<String>(),
                ),
                Block::Image { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        (!text.trim().is_empty()).then_some(text)
    }

    pub(crate) fn set_selected_text(&mut self, text: String) {
        if self.touch_select && self.pending.is_none() {
            self.selected_text = text;
        }
    }

    pub(crate) fn selected_text(&self) -> Option<String> {
        (self.touch_select && !self.selected_text.trim().is_empty())
            .then(|| self.selected_text.clone())
    }

    pub(crate) fn selection_enabled(&self) -> bool {
        self.touch_select
    }

    pub fn set_fullscreen(&mut self, ctx: &egui::Context, enabled: bool) {
        if self.fullscreen == enabled {
            return;
        }
        if enabled {
            self.restore_fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            self.restore_contents = self.contents;
            self.contents = false;
        } else {
            self.contents = self.restore_contents;
        }
        self.fullscreen = enabled;
        self.focus_page = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
            enabled || self.restore_fullscreen,
        ));
        ctx.request_repaint();
    }

    fn page_numbers(&self) -> (usize, usize) {
        if let Some(layout) = &self.paper_layout {
            let count = layout.pages.len().max(1);
            let current = ((self.scroll_y + self.viewport_height * 0.35 - PAPER_GAP).max(0.0)
                / layout.stride())
            .floor() as usize
                + 1;
            return (current.min(count), count);
        }
        if self.viewport_height <= 0.0 || self.scroll_max <= 1.0 {
            return (1, 1);
        }
        let count =
            ((self.scroll_max + self.viewport_height) / self.viewport_height).ceil() as usize;
        let current = if self.scroll_y >= self.scroll_max - 1.0 {
            count
        } else {
            (self.scroll_y / self.viewport_height).floor() as usize + 1
        };
        (current.min(count), count)
    }

    fn go(&mut self, chapter: usize, anchor: String, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        self.selected_text.clear();
        ctx.plugin::<egui::text_selection::LabelSelectionState>()
            .lock()
            .clear_selection();
        if chapter == self.chapter {
            self.jump = Some(self.page.anchors.get(&anchor).copied().unwrap_or(0));
            self.focus_page = true;
            return;
        }
        self.selected_text.clear();
        let Some(target) = self.book.as_ref().and_then(|b| b.chapters.get(chapter)) else {
            return;
        };
        let target = target.path.clone();
        let path = self.path.clone();
        let wake = ctx.clone();
        let (tx, rx) = mpsc::channel();
        match std::thread::Builder::new()
            .name("Polymath EPUB chapter".into())
            .spawn(move || {
                let result = archive(Path::new(&path))
                    .and_then(|mut z| load_page(&mut z, &target))
                    .map(|p| Loaded::Chapter(chapter, p));
                let _ = tx.send(result);
                wake.request_repaint();
            }) {
            Ok(_) => {
                self.pending = Some(rx);
                self.focus_page = true;
                self.anchor = anchor;
                self.error.clear();
            }
            Err(e) => self.error = e.to_string(),
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui, dark: bool, keyboard_enabled: bool) {
        if let Some(rx) = &self.pending {
            let result = match rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("EPUB loading stopped unexpectedly.".into()))
                }
                _ => None,
            };
            if let Some(result) = result {
                self.pending = None;
                self.paper_layout = None;
                self.selected_text.clear();
                match result {
                    Ok(Loaded::Book(book, page)) => {
                        self.book = Some(book);
                        self.page = page;
                        self.jump = Some(0);
                    }
                    Ok(Loaded::Chapter(index, page)) => {
                        self.chapter = index;
                        self.jump = Some(page.anchors.get(&self.anchor).copied().unwrap_or(0));
                        self.page = page;
                        self.textures.clear();
                        self.scroll_y = 0.0;
                        self.scroll_max = 0.0;
                    }
                    Err(e) => self.error = e,
                }
            }
        }
        let ctx = ui.ctx().clone();
        let book_fonts_ready = crate::mobile::enabled(&ctx) && ensure_book_fonts(&ctx);
        let p = crate::ui_kit::chrome(dark);
        let theme = crate::ui_kit::theme(dark, crate::Workspace::Reader);
        let accent = crate::Workspace::Reader.accent(dark);
        let page_id = ui.id().with(("epub-reading-focus", &self.path));
        let narrow = ui.available_width() < 620.0;
        ui.set_clip_rect(ui.clip_rect().intersect(ui.available_rect_before_wrap()));
        let home_fonts_ready = crate::home_fonts::ready(&ctx);
        let can_keys = keyboard_enabled
            && ui.is_enabled()
            && ctx.memory(|m| m.top_modal_layer().is_none())
            && !egui::Popup::is_any_open(&ctx);
        let focused = ctx.memory(|m| m.focused());
        let toc_focused = self.toc_ids.iter().position(|id| Some(*id) == focused);
        self.keyboard_focus = if focused == Some(page_id) {
            "reading"
        } else if toc_focused.is_some() {
            "contents"
        } else {
            "controls"
        };
        if can_keys
            && self.compact_contents_id.is_some()
            && focused == self.compact_contents_id
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F6))
        {
            self.focus_page = true;
        }
        let mut focus_toc = None;
        let mut go = None;
        let mut scroll_key = None;
        let escape_owner = egui::Id::new("epub-preview-fullscreen-escape");
        let escape = craft::keymap::Chord::plain(craft::keymap::Key::Escape);
        let phone_sheet_open =
            crate::mobile::enabled(&ctx) && (self.contents || self.phone_view_open);
        let mut toggle_fullscreen = can_keys
            && self.fullscreen
            && !phone_sheet_open
            && crate::image_view::preview_keys_allowed(ui)
            && (craft::ui::runtime::keys::take_claimed(&ctx, escape_owner, escape)
                || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)));
        if can_keys && focused == Some(page_id) {
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    page_id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Plus)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::Equals)
                {
                    self.zoom = (self.zoom + 0.1).min(3.0);
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Minus) {
                    self.zoom = (self.zoom - 0.1).max(0.5);
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Num0) {
                    self.zoom = 1.0;
                    scroll_key = Some(egui::Key::Home);
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::F) {
                    toggle_fullscreen = true;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) && self.chapter > 0 {
                    go = Some((self.chapter - 1, String::new()));
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
                    && self
                        .book
                        .as_ref()
                        .is_some_and(|b| self.chapter + 1 < b.chapters.len())
                {
                    go = Some((self.chapter + 1, String::new()));
                }
                for key in [
                    egui::Key::ArrowDown,
                    egui::Key::ArrowUp,
                    egui::Key::PageDown,
                    egui::Key::PageUp,
                    egui::Key::Home,
                    egui::Key::End,
                ] {
                    if i.consume_key(egui::Modifiers::NONE, key) {
                        scroll_key = Some(key);
                    }
                }
                if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Space) {
                    scroll_key = Some(egui::Key::PageUp);
                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Space) {
                    scroll_key = Some(egui::Key::PageDown);
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::C) {
                    self.contents = !self.contents;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::F6) {
                    self.contents = true;
                    focus_toc = self
                        .book
                        .as_ref()
                        .and_then(|b| b.toc.iter().position(|t| t.chapter == self.chapter))
                        .or(Some(0));
                }
            });
        } else if can_keys && let Some(index) = toc_focused {
            ctx.input_mut(|i| {
                let count = self.book.as_ref().map_or(0, |b| b.toc.len());
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                    focus_toc = Some((index + 1).min(count.saturating_sub(1)));
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                    focus_toc = Some(index.saturating_sub(1));
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                    focus_toc = Some(0);
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                    focus_toc = Some(count.saturating_sub(1));
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::PageDown) {
                    focus_toc = Some((index + 8).min(count.saturating_sub(1)));
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::PageUp) {
                    focus_toc = Some(index.saturating_sub(8));
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::F6) {
                    self.focus_page = true;
                }
            });
        }
        ui.painter()
            .rect_filled(ui.available_rect_before_wrap(), 0.0, p.canvas);
        if crate::mobile::enabled(&ctx) {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // The phone shell's 12pt button padding would make Select
                    // wider than its reserved 54pt cell and push View offscreen.
                    ui.spacing_mut().button_padding.x = 6.0;
                    let chapter_width = (ui.available_width() - 238.0).max(48.0);
                    ui.horizontal(|ui| {
                        let count = self.book.as_ref().map_or(0, |book| book.chapters.len());
                        let previous = ui.add_enabled(
                            self.chapter > 0 && self.pending.is_none(),
                            egui::Button::new("‹").min_size(egui::vec2(48.0, 48.0)),
                        );
                        previous.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                self.chapter > 0,
                                "Previous chapter",
                            )
                        });
                        if previous.clicked() {
                            go = Some((self.chapter - 1, String::new()));
                        }
                        if ui
                            .add_sized(
                                [chapter_width, 48.0],
                                egui::Button::new(format!("{} / {}", self.chapter + 1, count))
                                    .truncate()
                                    .selected(self.contents),
                            )
                            .clicked()
                        {
                            self.contents = !self.contents;
                            self.phone_view_open = false;
                        }
                        let next = ui.add_enabled(
                            self.chapter + 1 < count && self.pending.is_none(),
                            egui::Button::new("›").min_size(egui::vec2(48.0, 48.0)),
                        );
                        next.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                self.chapter + 1 < count,
                                "Next chapter",
                            )
                        });
                        if next.clicked() {
                            go = Some((self.chapter + 1, String::new()));
                        }
                        if ui
                            .add_sized(
                                [54.0, 48.0],
                                egui::Button::new(
                                    egui::RichText::new(if self.touch_select {
                                        "Scroll"
                                    } else {
                                        "Select"
                                    })
                                    .size(13.0),
                                )
                                .truncate()
                                .selected(self.touch_select),
                            )
                            .clicked()
                        {
                            self.touch_select = !self.touch_select;
                            self.selected_text.clear();
                            ctx.plugin::<egui::text_selection::LabelSelectionState>()
                                .lock()
                                .clear_selection();
                        }
                        if ui
                            .add_sized(
                                [64.0, 48.0],
                                egui::Button::new("View").selected(self.phone_view_open),
                            )
                            .clicked()
                        {
                            self.phone_view_open = !self.phone_view_open;
                            self.contents = false;
                        }
                    });
                });
        } else {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            ui.horizontal_wrapped(|ui| {
                use egui_shadcn::{Button, ButtonSize, ButtonVariant};
                if Button::new("Contents").size(ButtonSize::Sm)
                    .variant(if self.contents { ButtonVariant::Secondary } else { ButtonVariant::Ghost })
                    .show(ui, &theme).on_hover_text("Show or hide contents (C while reading)").clicked() {
                    self.contents = !self.contents;
                }
                ui.separator();
                if let Some(book) = &self.book {
                    if Button::new("Previous").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)
                        .enabled(self.chapter > 0 && self.pending.is_none()).show(ui, &theme)
                        .on_hover_text("Previous section (Left arrow while reading)").clicked() {
                        go = Some((self.chapter - 1, String::new()));
                    }
                    ui.label(RichText::new(format!("{} / {}", self.chapter + 1, book.chapters.len())).size(12.0).color(p.muted));
                    if Button::new("Next").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)
                        .enabled(self.chapter + 1 < book.chapters.len() && self.pending.is_none()).show(ui, &theme)
                        .on_hover_text("Next section (Right arrow while reading)").clicked() {
                        go = Some((self.chapter + 1, String::new()));
                    }
                }
                ui.separator();
                if narrow {
                    ui.menu_button("View", |ui| {
                        ui.label(format!("Zoom: {:.0}%", self.zoom * 100.0));
                        ui.add(egui::Slider::new(&mut self.zoom, 0.5..=3.0).text("Zoom"));
                        if ui.button("Fit to page").clicked() {
                            self.zoom = 1.0;
                            scroll_key = Some(egui::Key::Home);
                            ui.close();
                        }
                        if ui.button(if self.fullscreen { "Exit fullscreen" } else { "Fullscreen" }).clicked() {
                            toggle_fullscreen = true;
                            ui.close();
                        }
                    });
                } else {
                if Button::new("−").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)
                    .enabled(self.zoom > 0.5).show(ui, &theme).on_hover_text("Zoom out (−)").clicked() {
                    self.zoom = (self.zoom - 0.1).max(0.5);
                }
                ui.menu_button(format!("{:.0}%", self.zoom * 100.0), |ui| {
                    ui.label("Page zoom");
                    ui.add(egui::Slider::new(&mut self.zoom, 0.5..=3.0).text("Zoom"));
                    ui.label("100% fits illustrations and reflows text.");
                });
                if Button::new("+").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)
                    .enabled(self.zoom < 3.0).show(ui, &theme).on_hover_text("Zoom in (+)").clicked() {
                    self.zoom = (self.zoom + 0.1).min(3.0);
                }
                if Button::new("Fit to page").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)
                    .show(ui, &theme).on_hover_text("Fit illustrations to the viewport; reset text zoom (0)").clicked() {
                    self.zoom = 1.0;
                    scroll_key = Some(egui::Key::Home);
                }
                if Button::new(if self.fullscreen { "Exit fullscreen" } else { "Fullscreen" })
                    .size(ButtonSize::Sm).variant(ButtonVariant::Ghost).show(ui, &theme)
                    .on_hover_text("Fullscreen reading (F); exit with Esc").clicked() {
                    toggle_fullscreen = true;
                }
                }
                ui.menu_button("Text size", |ui| {
                    ui.label("Reading text");
                    ui.add(egui::Slider::new(&mut self.text_size, 12.0..=32.0).suffix(" pt"));
                    if ui.button("Reset to 18 pt").clicked() { self.text_size = 18.0; }
                });
                ui.menu_button("Keys", |ui| {
                    ui.label(RichText::new("Reading shortcuts").strong());
                    for line in ["↑ / ↓  Scroll a little", "Page Up / Down  Scroll a page",
                        "Space / Shift+Space  Page down / up", "Home / End  Start / end of section",
                        "← / →  Previous / next section", "C  Show / hide contents",
                        "+ / −  Zoom in / out", "0  Reset zoom / fit illustrations",
                        "F  Fullscreen reading", "Esc  Exit fullscreen reading",
                        "F6  Switch reading / contents focus", "Tab / Shift+Tab  Move between controls",
                        "Enter  Activate a focused control"] { ui.label(line); }
                    ui.separator();
                    ui.label("Click the page to use reading shortcuts.\nIn Contents, ↑ / ↓ moves focus and Enter opens it.");
                });
                if self.pending.is_some() { ui.spinner(); ui.label(RichText::new("Loading…").color(p.muted)); }
            });
        });
        }
        if toggle_fullscreen {
            self.set_fullscreen(&ctx, !self.fullscreen);
        }
        if self.pending.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if !self.error.is_empty() {
            egui::Frame::new().inner_margin(12.0).show(ui, |ui| {
                ui.label(&self.error);
            });
        }
        ui.separator();
        self.toc_ids.clear();
        self.compact_contents_id = None;
        if let Some(book) = &self.book {
            if self.contents && narrow && !crate::mobile::enabled(&ctx) {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(12, 4))
                    .show(ui, |ui| {
                        ui.add_enabled_ui(self.pending.is_none(), |ui| {
                            let combo = egui::ComboBox::from_id_salt("epub-compact-contents")
                                .selected_text(&book.chapters[self.chapter].title)
                                .truncate()
                                .width(ui.available_width().min(360.0))
                                .show_ui(ui, |ui| {
                                    for entry in &book.toc {
                                        if ui
                                            .selectable_label(
                                                entry.chapter == self.chapter,
                                                &entry.title,
                                            )
                                            .clicked()
                                        {
                                            go = Some((entry.chapter, entry.anchor.clone()));
                                        }
                                    }
                                });
                            self.compact_contents_id = Some(combo.response.id);
                            if focus_toc.is_some() {
                                combo.response.request_focus();
                            }
                        });
                    });
            }
            egui::Panel::bottom(ui.id().with("epub-status"))
                .frame(
                    egui::Frame::new()
                        .fill(p.canvas)
                        .inner_margin(egui::Margin::symmetric(14, 6)),
                )
                .show(ui, |ui| {
                    // This row contains only reading progress, not touch controls.
                    ui.spacing_mut().interact_size.y = 16.0;
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let percent = if self.scroll_max > 0.0 {
                                (100.0 * self.scroll_y / self.scroll_max).round()
                            } else {
                                100.0
                            };
                            let (page, pages) = self.page_numbers();
                            let pagination = if narrow {
                                format!("Page {page}/{pages} · Section {}/{} · {percent:.0}%", self.chapter + 1, book.chapters.len())
                            } else {
                                format!("Page {page} of {pages} · Section {} of {} · {percent:.0}%", self.chapter + 1, book.chapters.len())
                            };
                            ui.label(
                                RichText::new(pagination)
                                    .size(12.0)
                                    .color(p.muted),
                            ).on_hover_text("Reflowed pages within this chapter. Counts change with text size and window size.");
                            if !narrow { ui.add(
                                egui::Label::new(
                                    RichText::new(&book.chapters[self.chapter].title)
                                        .size(11.0)
                                        .color(p.muted),
                                )
                                .truncate(),
                            ); }
                        });
                    });
                });
            if self.contents && !narrow && !crate::mobile::enabled(&ctx) {
                egui::Panel::left(ui.id().with("epub-contents"))
                    .resizable(true)
                    .default_size(216.0)
                    .size_range(170.0..=300.0)
                    .frame(egui::Frame::new().fill(p.canvas).inner_margin(12.0))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&book.title).size(14.0).strong().color(p.ink),
                            )
                            .wrap(),
                        );
                        if !book.author.is_empty() {
                            ui.label(RichText::new(&book.author).size(12.0).color(p.muted));
                        }
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(4.0);
                        let toc = egui::ScrollArea::vertical()
                            .id_salt(("epub-toc", &self.path))
                            .auto_shrink([false, false])
                            .max_height(ui.available_height())
                            .animated(false)
                            .show(ui, |ui| {
                                // Titles have variable height. Fixed-height show_rows loses the
                                // true scroll extent when long chapter names wrap.
                                for (index, entry) in book.toc.iter().enumerate() {
                                    let selected = entry.chapter == self.chapter;
                                    let label = RichText::new(&entry.title)
                                        .size(13.0)
                                        .color(if selected { accent } else { p.ink });
                                    let response = ui.add_enabled(
                                        self.pending.is_none(),
                                        egui::Button::new(label)
                                            .wrap()
                                            .selected(selected)
                                            .frame_when_inactive(selected)
                                            .right_text("")
                                            .min_size(egui::vec2(ui.available_width(), 32.0)),
                                    );
                                    self.toc_ids.push(response.id);
                                    if focus_toc == Some(index) {
                                        response.request_focus();
                                        response.scroll_to_me(None);
                                    }
                                    if response.gained_focus() {
                                        response.scroll_to_me(None);
                                    }
                                    if response.has_focus() {
                                        ctx.memory_mut(|m| {
                                            m.set_focus_lock_filter(
                                                response.id,
                                                egui::EventFilter {
                                                    vertical_arrows: true,
                                                    ..Default::default()
                                                },
                                            )
                                        });
                                    }
                                    if response.on_hover_text(&entry.title).clicked() {
                                        go = Some((entry.chapter, entry.anchor.clone()));
                                    }
                                    ui.add_space(3.0);
                                }
                            });
                        self.toc_scroll_y = toc.state.clamped_offset().y;
                    });
            }
            egui::CentralPanel::default().frame(egui::Frame::new().fill(p.canvas)).show(ui, |ui| {
                let viewport = ui.available_rect_before_wrap();
                self.viewport_height = viewport.height();
                if crate::mobile::enabled(&ctx) && self.touch_select && can_keys && !self.contents && !self.phone_view_open {
                    if ctx.input(|input| input.pointer.primary_pressed() && input.pointer.interact_pos().is_some_and(|pos| viewport.contains(pos))) {
                        self.selected_text.clear();
                    }
                    ctx.data_mut(|data| data.insert_temp(egui::Id::new("phone-selection-target"), (self.path.clone(), viewport)));
                }
                polymath_mobile_ui::apply_scroll_style(ui);
                if !self.touch_select && can_keys && !self.contents && !self.phone_view_open {
                    polymath_mobile_ui::touch::reading_surface(ui, viewport);
                }
                if can_keys && ui.rect_contains_pointer(viewport) {
                    let delta = ctx.input(|i| i.zoom_delta());
                    if (delta - 1.0).abs() > f32::EPSILON {
                        self.zoom = (self.zoom * delta).clamp(0.5, 3.0);
                    }
                }
                let page_response = ui.interact(viewport, page_id, egui::Sense::click());
                page_response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Document, true, "Book reading area"));
                let clicked_page = ui.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|pos| viewport.contains(pos))) && page_response.contains_pointer();
                if can_keys && (self.focus_page || clicked_page || focused.is_none()) {
                    page_response.request_focus();
                    self.focus_page = false;
                }
                if page_response.has_focus() {
                    ctx.memory_mut(|m| m.set_focus_lock_filter(page_id, egui::EventFilter {
                        horizontal_arrows: true, vertical_arrows: true, ..Default::default()
                    }));
                }
                let image_only = !self.page.blocks.is_empty() && self.page.blocks.iter().all(|b| matches!(b, Block::Image { .. }));
                let phone_book = crate::mobile::enabled(&ctx) && !image_only;
                let mut reflow_offset = None;
                if phone_book {
                    let width = (viewport.width() - 24.0).clamp(160.0, 620.0);
                    let size = self.text_size * self.zoom;
                    let revision = ctx.fonts_mut(|fonts| fonts.cache_revision_and_mark_used());
                    let changed = self.paper_layout.as_ref().is_none_or(|layout| {
                        layout.width != width || layout.text_size != size || layout.ink != p.ink || layout.revision != revision
                    });
                    if changed {
                        self.selected_text.clear();
                        ctx.plugin::<egui::text_selection::LabelSelectionState>().lock().clear_selection();
                        let anchor = self.paper_layout.as_ref().and_then(|layout| layout.anchor(self.scroll_y));
                        let layout = layout_book(ui, &self.page, &self.textures, width, size, p.ink, book_fonts_ready);
                        reflow_offset = anchor.and_then(|(block, byte)| layout.offset_of(block, byte));
                        self.paper_layout = Some(layout);
                    }
                    if let Some(block) = self.jump.take() {
                        reflow_offset = self.paper_layout.as_ref().and_then(|layout| layout.offset_of(block, 0));
                    }
                } else {
                    self.paper_layout = None;
                }
                let mut scroll = egui::ScrollArea::new([image_only && self.zoom > 1.0, true]).id_salt(("epub-page", &self.path, self.chapter))
                    .auto_shrink([false, false]).max_height(viewport.height()).animated(false)
                    .scroll_source(if self.touch_select {
                        egui::scroll_area::ScrollSource::SCROLL_BAR | egui::scroll_area::ScrollSource::MOUSE_WHEEL
                    } else { egui::scroll_area::ScrollSource::default() })
                    .scroll_bar_visibility(if crate::mobile::enabled(&ctx) { egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded }
                        else { egui::scroll_area::ScrollBarVisibility::AlwaysVisible });
                if let Some(offset) = reflow_offset { scroll = scroll.vertical_scroll_offset(offset); }
                if let Some(key) = scroll_key {
                    let page_step = (viewport.height() * 0.85).max(40.0);
                    let target = match key {
                        egui::Key::ArrowDown => self.scroll_y + 48.0,
                        egui::Key::ArrowUp => self.scroll_y - 48.0,
                        egui::Key::PageDown => self.scroll_y + page_step,
                        egui::Key::PageUp => self.scroll_y - page_step,
                        egui::Key::Home => 0.0,
                        egui::Key::End => self.scroll_max,
                        _ => self.scroll_y,
                    };
                    scroll = scroll.vertical_scroll_offset(target.clamp(0.0, self.scroll_max));
                }
                if self.jump == Some(0) { scroll = scroll.vertical_scroll_offset(0.0); }
                let output = scroll.show(ui, |ui| {
                    if phone_book && let Some(layout) = &self.paper_layout {
                        paint_book(ui, layout, &mut self.page, &mut self.textures, &self.path, self.chapter, self.touch_select, p);
                        return;
                    }
                    let phone = crate::mobile::enabled(&ctx);
                    let available = (viewport.width() - if phone { 4.0 } else { 16.0 }).max(80.0);
                    let text_size = self.text_size * self.zoom;
                    let image_width = self.page.blocks.iter().enumerate().filter_map(|(index, block)| {
                        if let Block::Image { pixels, .. } = block {
                            let size = pixels.as_ref().map(|p| egui::vec2(p.width() as f32, p.height() as f32))
                                .or_else(|| self.textures.get(&index).map(|t| t.size_vec2()))?;
                            Some(size.x * ((available - 32.0).max(80.0) / size.x)
                                .min((viewport.height() - 56.0).max(40.0) / size.y) * self.zoom)
                        } else { None }
                    }).fold(0.0_f32, f32::max);
                    // Prose fills the reading pane independently of typography.
                    // Zoom reflows text within this width instead of changing
                    // the page margins or imposing a fixed-width column.
                    let column = if image_only { image_width.max(available - 32.0) }
                        else { (available - if phone { 0.0 } else { 16.0 }).max(40.0) };
                    let gutter = ((available - column) * 0.5).max(0.0);
                    ui.add_space(if phone { 8.0 } else { 20.0 });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(gutter);
                        ui.vertical(|ui| {
                            ui.set_width(column);
                            let padding = if image_only { 0 } else if phone { 10 } else { 16 };
                            egui::Frame::new().fill(if image_only { p.canvas } else { p.surface })
                                .inner_margin(padding).show(ui, |ui| {
                                    ui.set_width((column - 2.0 * padding as f32).max(40.0));
                                    if !image_only {
                                        ui.set_min_height((viewport.height() - 76.0).max(0.0));
                                    }
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    for (index, block) in self.page.blocks.iter_mut().enumerate() {
                                        let response = match block {
                                            Block::Text { spans, heading } => {
                                                if *heading > 0 { ui.add_space(8.0); }
                                                let size = text_size * match *heading { 1 => 1.6, 2 => 1.3, 3 => 1.12, _ => 1.0 };
                                                let mut job = LayoutJob::default();
                                                for span in spans {
                                                    job.append(&span.text, 0.0, TextFormat {
                                                        font_id: egui::FontId::new(size, if span.code { egui::FontFamily::Monospace }
                                                            else if home_fonts_ready && (span.bold || *heading > 0) { crate::home_fonts::heading(size).family }
                                                            else { egui::FontFamily::Proportional }),
                                                        color: p.ink, italics: span.italic,
                                                        line_height: Some(size * 1.6), ..Default::default()
                                                    });
                                                }
                                                ui.add(egui::Label::new(job).wrap().selectable(self.touch_select || !crate::mobile::enabled(&ctx)))
                                            }
                                            Block::Image { pixels, alt } => {
                                                if let Some(pixels) = pixels.take() {
                                                    let pixels = egui::ColorImage::from_rgba_unmultiplied([pixels.width() as usize, pixels.height() as usize], pixels.as_raw());
                                                    self.textures.insert(index, ctx.load_texture(format!("epub:{}:{}:{index}", self.path, self.chapter), pixels, Default::default()));
                                                }
                                                if let Some(texture) = self.textures.get(&index) {
                                                    let natural = texture.size_vec2();
                                                    let mut factor = (ui.available_width() / natural.x).min(1.0);
                                                    if image_only {
                                                        factor = ((available - 32.0).max(80.0) / natural.x)
                                                            .min((viewport.height() - 56.0).max(40.0) / natural.y) * self.zoom;
                                                    }
                                                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                                                        ui.add(egui::Image::new(texture).fit_to_exact_size(natural * factor).alt_text(alt.as_str()))
                                                    }).inner
                                                } else { ui.label(RichText::new(alt.as_str()).italics().color(p.muted)) }
                                            }
                                        };
                                        if self.jump == Some(index) {
                                            response.scroll_to_me(Some(egui::Align::TOP));
                                            self.jump = None;
                                        }
                                        ui.add_space(if image_only { 0.0 } else { 14.0 });
                                    }
                                });
                        });
                    });
                    ui.add_space(24.0);
                });
                self.scroll_y = output.state.clamped_offset().y;
                self.scroll_max = (output.content_size.y - output.inner_rect.height()).max(0.0);
                if page_response.has_focus() && !crate::mobile::enabled(&ctx) {
                    ui.painter().rect_stroke(viewport.shrink(2.0), 4.0, egui::Stroke::new(1.0, accent), egui::StrokeKind::Inside);
                }
            });
        }
        if crate::mobile::enabled(&ctx) && self.contents {
            let mut chosen = None;
            let closed = crate::ui_kit::mobile_action_sheet(
                &ctx,
                egui::Id::new("epub-phone-chapters"),
                "Chapters",
                self.book.as_ref().map(|book| book.title.as_str()),
                dark,
                |ui| {
                    polymath_mobile_ui::apply_scroll_style(ui);
                    polymath_mobile_ui::touch::reading_surface(ui, ui.available_rect_before_wrap());
                    if let Some(book) = &self.book {
                        ui.add_enabled_ui(self.pending.is_none(), |ui| {
                            for entry in &book.toc {
                                if crate::ui_kit::mobile_action_row(
                                    ui,
                                    &entry.title,
                                    "book",
                                    None,
                                    entry.chapter == self.chapter,
                                    dark,
                                )
                                .clicked()
                                {
                                    chosen = Some((entry.chapter, entry.anchor.clone()));
                                }
                            }
                        });
                    }
                },
            );
            if closed || chosen.is_some() {
                self.contents = false;
            }
            if chosen.is_some() {
                go = chosen;
            }
        }
        if crate::mobile::enabled(&ctx) && self.phone_view_open {
            let mut fullscreen = false;
            let closed = crate::ui_kit::mobile_action_sheet(
                &ctx,
                egui::Id::new("epub-phone-view"),
                "Reading view",
                None,
                dark,
                |ui| {
                    polymath_mobile_ui::apply_control_style(ui);
                    ui.label("Text size");
                    ui.add(egui::Slider::new(&mut self.text_size, 12.0..=32.0).suffix(" pt"));
                    ui.label("Zoom");
                    ui.add(egui::Slider::new(&mut self.zoom, 0.5..=3.0));
                    if ui
                        .checkbox(&mut self.touch_select, "Select text instead of scrolling")
                        .changed()
                    {
                        self.selected_text.clear();
                        ctx.plugin::<egui::text_selection::LabelSelectionState>()
                            .lock()
                            .clear_selection();
                    }
                    if self.touch_select {
                        ui.label("Drag across words to select. Double-tap a word to select it.");
                        if ui
                            .add_enabled(
                                !self.selected_text.is_empty(),
                                egui::Button::new("Copy selection")
                                    .min_size(egui::vec2(ui.available_width(), 48.0)),
                            )
                            .clicked()
                        {
                            ui.ctx().copy_text(self.selected_text.clone());
                        }
                    }
                    if crate::ui_kit::mobile_action_row(
                        ui,
                        "Fit to page",
                        "maximize",
                        Some("Reset zoom and fit illustrations"),
                        false,
                        dark,
                    )
                    .clicked()
                    {
                        self.zoom = 1.0;
                    }
                    if crate::ui_kit::mobile_action_row(
                        ui,
                        if self.fullscreen {
                            "Exit fullscreen"
                        } else {
                            "Fullscreen"
                        },
                        "maximize",
                        None,
                        self.fullscreen,
                        dark,
                    )
                    .clicked()
                    {
                        fullscreen = true;
                    }
                },
            );
            if closed || fullscreen {
                self.phone_view_open = false;
            }
            if fullscreen {
                self.set_fullscreen(&ctx, !self.fullscreen);
            }
        }
        if let Some((chapter, anchor)) = go {
            self.go(chapter, anchor, &ctx);
        }
        let phone_sheet_open =
            crate::mobile::enabled(&ctx) && (self.contents || self.phone_view_open);
        if keyboard_enabled
            && self.fullscreen
            && !phone_sheet_open
            && crate::image_view::preview_keys_allowed(ui)
        {
            craft::ui::runtime::keys::capture(&ctx, escape_owner, escape);
        }
    }
    pub fn inspect(&self) -> serde_json::Value {
        let (page, page_count) = self.page_numbers();
        serde_json::json!({"path": self.path, "readOnly": true, "loading": self.pending.is_some(), "title": self.book.as_ref().map(|b| &b.title), "chapter": self.chapter + 1, "chapterCount": self.book.as_ref().map(|b| b.chapters.len()), "error": self.error, "scrollY": self.scroll_y, "scrollMax": self.scroll_max, "contentsVisible": self.contents, "contentsScrollY": self.toc_scroll_y, "textSize": self.text_size, "keyboardFocus": self.keyboard_focus, "zoom": self.zoom, "fullscreen": self.fullscreen, "page": page, "pageCount": page_count, "selectionEnabled": self.touch_select, "selectedText": self.selected_text, "paperWidth": self.paper_layout.as_ref().map(|layout|layout.width), "paperHeight": self.paper_layout.as_ref().map(|layout|layout.height)})
    }
}

const BOOK_REGULAR: &str = "polymath-book";
const BOOK_ITALIC: &str = "polymath-book-italic";
const PAPER_GAP: f32 = 16.0;
const PAPER_MARGIN: f32 = 20.0;

/// Add book typography without replacing an editor's or the shell's font definitions.
fn ensure_book_fonts(ctx: &egui::Context) -> bool {
    let ready = ctx.fonts(|fonts| {
        [BOOK_REGULAR, BOOK_ITALIC].iter().all(|name| {
            fonts
                .definitions()
                .families
                .contains_key(&egui::FontFamily::Name((*name).into()))
        })
    });
    if ready {
        return true;
    }
    let generation = ctx.cumulative_pass_nr();
    let fallbacks = ctx.fonts(|fonts| {
        let definitions = fonts.definitions();
        definitions
            .families
            .get(&egui::FontFamily::Proportional)
            .into_iter()
            .flatten()
            .filter_map(|name| {
                definitions
                    .font_data
                    .get(name)
                    .map(|data| (name.clone(), data.clone()))
            })
            .collect::<Vec<_>>()
    });
    for (family, bytes) in [
        (
            BOOK_REGULAR,
            include_bytes!("../assets/fonts/literata/Literata[opsz,wght].ttf").as_slice(),
        ),
        (
            BOOK_ITALIC,
            include_bytes!("../assets/fonts/literata/Literata-Italic[opsz,wght].ttf").as_slice(),
        ),
    ] {
        let family = egui::FontFamily::Name(family.into());
        ctx.add_font(egui::epaint::text::FontInsert::new(
            &format!("{family:?}-{generation}"),
            egui::FontData::from_static(bytes),
            vec![egui::epaint::text::InsertFontFamily {
                family: family.clone(),
                priority: egui::epaint::text::FontPriority::Highest,
            }],
        ));
        for (name, data) in &fallbacks {
            ctx.add_font(egui::epaint::text::FontInsert::new(
                &format!("{family:?}-{generation}-{name}"),
                (**data).clone(),
                vec![egui::epaint::text::InsertFontFamily {
                    family: family.clone(),
                    priority: egui::epaint::text::FontPriority::Lowest,
                }],
            ));
        }
    }
    ctx.request_repaint();
    false
}

struct BookPiece {
    block: usize,
    bytes: std::ops::Range<usize>,
    y: f32,
    size: egui::Vec2,
    text: Option<std::sync::Arc<egui::Galley>>,
}
#[derive(Default)]
struct BookPaper {
    pieces: Vec<BookPiece>,
}
struct BookLayout {
    width: f32,
    height: f32,
    text_size: f32,
    ink: egui::Color32,
    revision: egui::epaint::text::FontCacheRevision,
    pages: Vec<BookPaper>,
}
impl BookLayout {
    fn stride(&self) -> f32 {
        self.height + PAPER_GAP
    }
    fn height(&self) -> f32 {
        self.pages.len() as f32 * self.stride() + PAPER_GAP
    }
    /// Source coordinates survive a font/zoom change, unlike pixel scroll offsets.
    fn anchor(&self, scroll_y: f32) -> Option<(usize, usize)> {
        self.pages
            .iter()
            .enumerate()
            .flat_map(|(page, paper)| {
                paper
                    .pieces
                    .iter()
                    .map(move |piece| (PAPER_GAP + page as f32 * self.stride() + piece.y, piece))
            })
            .find(|(y, piece)| y + piece.size.y >= scroll_y)
            .map(|(y, piece)| {
                let mut byte = piece.bytes.start;
                if let Some(galley) = &piece.text {
                    for row in &galley.rows {
                        if y + row.rect().bottom() >= scroll_y {
                            break;
                        }
                        byte += row
                            .glyphs
                            .iter()
                            .map(|glyph| glyph.chr.len_utf8())
                            .sum::<usize>()
                            + usize::from(row.ends_with_newline);
                    }
                }
                (piece.block, byte)
            })
    }
    fn offset_of(&self, block: usize, byte: usize) -> Option<f32> {
        self.pages.iter().enumerate().find_map(|(page, paper)| {
            paper
                .pieces
                .iter()
                .find(|piece| {
                    piece.block == block && (piece.bytes.contains(&byte) || piece.bytes.is_empty())
                })
                .map(|piece| {
                    let mut row_y = 0.0;
                    if let Some(galley) = &piece.text {
                        let mut row_byte = piece.bytes.start;
                        for row in &galley.rows {
                            let next = row_byte
                                + row
                                    .glyphs
                                    .iter()
                                    .map(|glyph| glyph.chr.len_utf8())
                                    .sum::<usize>()
                                + usize::from(row.ends_with_newline);
                            row_y = row.rect().top();
                            if byte < next {
                                break;
                            }
                            row_byte = next;
                        }
                    }
                    (PAPER_GAP + page as f32 * self.stride() + piece.y + row_y - PAPER_MARGIN)
                        .max(0.0)
                })
        })
    }
}

fn book_job(
    spans: &[crate::epub_document::Span],
    heading: u8,
    size: f32,
    width: f32,
    ink: egui::Color32,
    serif: bool,
) -> LayoutJob {
    let size = size
        * match heading {
            1 => 1.45,
            2 => 1.25,
            3 => 1.1,
            _ => 1.0,
        };
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    for span in spans {
        let family = if span.code {
            egui::FontFamily::Monospace
        } else if serif {
            egui::FontFamily::Name(
                if span.italic {
                    BOOK_ITALIC
                } else {
                    BOOK_REGULAR
                }
                .into(),
            )
        } else {
            egui::FontFamily::Proportional
        };
        let mut format = TextFormat {
            font_id: egui::FontId::new(size, family),
            color: ink,
            italics: span.italic && !serif,
            line_height: Some(size * if heading > 0 { 1.25 } else { 1.45 }),
            ..Default::default()
        };
        if serif && !span.code {
            format.coords = egui::epaint::text::VariationCoords::new([
                (
                    egui::epaint::text::Tag::new(b"wght"),
                    if span.bold || heading > 0 {
                        650.0
                    } else {
                        400.0
                    },
                ),
                (egui::epaint::text::Tag::new(b"opsz"), size),
            ]);
        }
        job.append(&span.text, 0.0, format);
    }
    job
}

/// Preserve UTF-8 and inline styles when a paragraph continues on the next paper page.
fn book_slice(job: &LayoutJob, range: std::ops::Range<usize>) -> LayoutJob {
    let mut result = LayoutJob::default();
    result.wrap = job.wrap.clone();
    for section in &job.sections {
        let start = section.byte_range.start.0.max(range.start);
        let end = section.byte_range.end.0.min(range.end);
        if start < end {
            result.append(&job.text[start..end], 0.0, section.format.clone());
        }
    }
    result
}

fn layout_book(
    ui: &egui::Ui,
    page: &Page,
    textures: &HashMap<usize, egui::TextureHandle>,
    width: f32,
    size: f32,
    ink: egui::Color32,
    serif: bool,
) -> BookLayout {
    let height = width * std::f32::consts::SQRT_2;
    let content_width = width - 2.0 * PAPER_MARGIN;
    let bottom = height - PAPER_MARGIN - 20.0;
    let revision = ui
        .ctx()
        .fonts_mut(|fonts| fonts.cache_revision_and_mark_used());
    let mut layout = BookLayout {
        width,
        height,
        text_size: size,
        ink,
        revision,
        pages: vec![BookPaper::default()],
    };
    let mut y = PAPER_MARGIN;
    for (block, content) in page.blocks.iter().enumerate() {
        match content {
            Block::Text { spans, heading } => {
                let job = book_job(spans, *heading, size, content_width, ink, serif);
                if job.text.is_empty() {
                    continue;
                }
                let galley = ui.ctx().fonts_mut(|fonts| fonts.layout_job(job.clone()));
                // Rows end on Unicode character boundaries. Keep their original byte ranges.
                let mut byte = 0;
                let mut rows = Vec::with_capacity(galley.rows.len());
                for row in &galley.rows {
                    let count = row.glyphs.len() + usize::from(row.ends_with_newline);
                    let length = job.text[byte..]
                        .chars()
                        .take(count)
                        .map(char::len_utf8)
                        .sum::<usize>();
                    rows.push(byte..byte + length);
                    byte += length;
                }
                let mut first = 0;
                while first < rows.len() {
                    let mut end = first;
                    let row_top = galley.rows[first].rect().top();
                    while end < rows.len()
                        && galley.rows[end].rect().bottom() - row_top <= bottom - y
                    {
                        end += 1;
                    }
                    if end == first && y > PAPER_MARGIN {
                        layout.pages.push(BookPaper::default());
                        y = PAPER_MARGIN;
                        continue;
                    }
                    end = end.max(first + 1);
                    let mut fragment = ui.ctx().fonts_mut(|fonts| {
                        fonts.layout_job(book_slice(&job, rows[first].start..rows[end - 1].end))
                    });
                    // A continued fragment can shape differently at its new leading boundary.
                    while end > first + 1 && fragment.size().y > bottom - y {
                        end -= 1;
                        fragment = ui.ctx().fonts_mut(|fonts| {
                            fonts.layout_job(book_slice(&job, rows[first].start..rows[end - 1].end))
                        });
                    }
                    let piece = BookPiece {
                        block,
                        bytes: rows[first].start..rows[end - 1].end,
                        y,
                        size: fragment.size(),
                        text: Some(fragment),
                    };
                    y += piece.size.y;
                    if let Some(paper) = layout.pages.last_mut() {
                        paper.pieces.push(piece);
                    }
                    first = end;
                    if first < rows.len() {
                        layout.pages.push(BookPaper::default());
                        y = PAPER_MARGIN;
                    }
                }
                y += if *heading > 0 {
                    size * 0.55
                } else {
                    size * 0.65
                };
            }
            Block::Image { pixels, .. } => {
                let Some(natural) = pixels
                    .as_ref()
                    .map(|pixels| egui::vec2(pixels.width() as f32, pixels.height() as f32))
                    .or_else(|| textures.get(&block).map(egui::TextureHandle::size_vec2))
                else {
                    continue;
                };
                let factor = (content_width / natural.x)
                    .min((bottom - PAPER_MARGIN) / natural.y)
                    .min(1.0);
                let image_size = natural * factor;
                if y + image_size.y > bottom && y > PAPER_MARGIN {
                    layout.pages.push(BookPaper::default());
                    y = PAPER_MARGIN;
                }
                if let Some(paper) = layout.pages.last_mut() {
                    paper.pieces.push(BookPiece {
                        block,
                        bytes: 0..0,
                        y,
                        size: image_size,
                        text: None,
                    });
                }
                y += image_size.y + size;
            }
        }
    }
    layout
}

#[allow(clippy::too_many_arguments)]
fn paint_book(
    ui: &mut egui::Ui,
    layout: &BookLayout,
    page: &mut Page,
    textures: &mut HashMap<usize, egui::TextureHandle>,
    path: &str,
    chapter: usize,
    select: bool,
    palette: crate::ui_kit::Chrome,
) {
    let top = ui.cursor().top();
    let left = ui.available_rect_before_wrap().left()
        + ((ui.available_width() - layout.width) * 0.5).max(0.0);
    ui.allocate_space(egui::vec2(ui.available_width(), layout.height()));
    for (number, paper) in layout.pages.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(left, top + PAPER_GAP + number as f32 * layout.stride()),
            egui::vec2(layout.width, layout.height),
        );
        if !ui.is_rect_visible(rect) {
            continue;
        }
        ui.painter().rect_filled(rect, 2.0, palette.surface);
        ui.painter().rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(1.0, palette.line),
            egui::StrokeKind::Inside,
        );
        for (index, piece) in paper.pieces.iter().enumerate() {
            let pos = egui::pos2(rect.left() + PAPER_MARGIN, rect.top() + piece.y);
            let bounds = egui::Rect::from_min_size(
                pos,
                egui::vec2(layout.width - PAPER_MARGIN * 2.0, piece.size.y),
            );
            let mut piece_ui = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("book-text", chapter, number, index))
                    .max_rect(bounds)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let ui = &mut piece_ui;
            {
                if let Some(text) = &piece.text {
                    let label = egui::Label::new(text.clone()).selectable(select);
                    ui.add(if select {
                        label.sense(egui::Sense::click_and_drag())
                    } else {
                        label
                    });
                } else if let Some(Block::Image { pixels, alt }) = page.blocks.get_mut(piece.block)
                {
                    if let Some(pixels) = pixels.take() {
                        let image = egui::ColorImage::from_rgba_unmultiplied(
                            [pixels.width() as usize, pixels.height() as usize],
                            pixels.as_raw(),
                        );
                        textures.insert(
                            piece.block,
                            ui.ctx().load_texture(
                                format!("epub:{path}:{chapter}:{}", piece.block),
                                image,
                                Default::default(),
                            ),
                        );
                    }
                    if let Some(texture) = textures.get(&piece.block) {
                        let image_rect = egui::Rect::from_min_size(
                            egui::pos2(rect.center().x - piece.size.x * 0.5, pos.y),
                            piece.size,
                        );
                        ui.place(
                            image_rect,
                            egui::Image::new(texture)
                                .fit_to_exact_size(piece.size)
                                .alt_text(alt.as_str()),
                        );
                    }
                }
            }
        }
        ui.painter().text(
            egui::pos2(rect.center().x, rect.bottom() - 16.0),
            egui::Align2::CENTER_CENTER,
            (number + 1).to_string(),
            egui::FontId::proportional(12.0),
            palette.muted,
        );
    }
}

#[cfg(test)]
mod paper_tests {
    use super::*;

    #[test]
    fn portrait_pages_preserve_styled_unicode_text_and_fit_the_paper() {
        let ctx = egui::Context::default();
        let text =
            "A quiet café — 日本語 — हिन्दी. A paragraph continues naturally across the page. "
                .repeat(70);
        let page = Page {
            blocks: vec![Block::Text {
                spans: vec![crate::epub_document::Span {
                    text: text.clone(),
                    italic: true,
                    ..Default::default()
                }],
                heading: 0,
            }],
            ..Default::default()
        };
        let mut output = ctx.run_ui(Default::default(), |ui| {
            for width in [296.0, 336.0, 388.0] {
                for size in [16.0, 18.0, 28.0, 48.0] {
                    let layout = layout_book(
                        ui,
                        &page,
                        &HashMap::new(),
                        width,
                        size,
                        egui::Color32::BLACK,
                        false,
                    );
                    assert!(layout.pages.len() > 1);
                    assert!(
                        (layout.height / layout.width - std::f32::consts::SQRT_2).abs() < 0.001
                    );
                    let mut restored = String::new();
                    for paper in &layout.pages {
                        for piece in &paper.pieces {
                            assert!(piece.y >= PAPER_MARGIN);
                            assert!(
                                piece.y + piece.size.y <= layout.height - PAPER_MARGIN - 19.0,
                                "text exceeded paper at {width}/{size}: {:?}",
                                piece.size
                            );
                            let galley = piece.text.as_ref().expect("text fragment");
                            assert!(
                                galley
                                    .job
                                    .sections
                                    .iter()
                                    .all(|section| section.format.italics)
                            );
                            restored.push_str(&galley.job.text);
                        }
                    }
                    assert_eq!(
                        restored, text,
                        "pagination must neither drop nor invent text"
                    );
                }
            }
        });
        output.textures_delta.clear();
    }

    #[test]
    fn zoom_reflows_around_the_same_source_position() {
        let ctx = egui::Context::default();
        let page = Page {
            blocks: vec![Block::Text {
                spans: vec![crate::epub_document::Span {
                    text: "Books keep a reader's place while their typography changes. "
                        .repeat(180),
                    ..Default::default()
                }],
                heading: 0,
            }],
            ..Default::default()
        };
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let old = layout_book(
                ui,
                &page,
                &HashMap::new(),
                336.0,
                18.0,
                egui::Color32::BLACK,
                false,
            );
            let new = layout_book(
                ui,
                &page,
                &HashMap::new(),
                336.0,
                24.0,
                egui::Color32::BLACK,
                false,
            );
            let (block, byte) = old
                .anchor(old.stride() * 4.0 + 160.0)
                .expect("reading position");
            assert!(byte > 0);
            let target = new
                .offset_of(block, byte)
                .expect("source text retained after zoom");
            assert!(target > new.stride());
            let (new_block, nearby) = new
                .anchor(target + PAPER_MARGIN + 1.0)
                .expect("new reading position");
            assert_eq!(new_block, block);
            assert!(
                byte.abs_diff(nearby) < 100,
                "position should remain within a reflowed line: {byte} vs {nearby}"
            );
        });
        output.textures_delta.clear();
    }

    #[test]
    fn book_fonts_use_bundled_serif_without_replacing_shell_fonts() {
        let ctx = egui::Context::default();
        let mut original = Vec::new();
        let mut initial = ctx.run_ui(Default::default(), |ui| {
            original = ui.ctx().fonts(|fonts| {
                fonts.definitions().families[&egui::FontFamily::Proportional].clone()
            });
        });
        initial.textures_delta.clear();
        for _ in 0..3 {
            let mut output = ctx.run_ui(Default::default(), |ui| {
                ensure_book_fonts(ui.ctx());
            });
            output.textures_delta.clear();
        }
        assert!(ensure_book_fonts(&ctx));
        ctx.fonts(|fonts| {
            assert_eq!(
                fonts.definitions().families[&egui::FontFamily::Proportional],
                original
            );
            for name in [BOOK_REGULAR, BOOK_ITALIC] {
                let names = &fonts.definitions().families[&egui::FontFamily::Name(name.into())];
                assert!(names.len() > 1, "keep installed script fallback fonts");
            }
        });
    }
    #[test]
    fn book_select_mode_accepts_finger_drag_and_android_pointer_gone() {
        let ctx = egui::Context::default();
        let mut page = Page {
            blocks: vec![Block::Text {
                spans: vec![crate::epub_document::Span {
                    text: "Morning light makes reading easy.".into(),
                    ..Default::default()
                }],
                heading: 0,
            }],
            ..Default::default()
        };
        let mut textures = HashMap::new();
        let mut text_rect = egui::Rect::NOTHING;
        let mut selected = None;
        for step in 0..8 {
            let from = text_rect.left_center() + egui::vec2(1.0, 0.0);
            let to = from + egui::vec2(100.0, 0.0);
            let phase = match step {
                2 => Some(egui::TouchPhase::Start),
                3 | 4 => Some(egui::TouchPhase::Move),
                5 => Some(egui::TouchPhase::End),
                _ => None,
            };
            let mut events = Vec::new();
            if let Some(phase) = phase {
                let pos = if step == 2 {
                    from
                } else if step == 3 {
                    from.lerp(to, 0.5)
                } else {
                    to
                };
                events.push(egui::Event::Touch {
                    device_id: egui::TouchDeviceId(0),
                    id: egui::TouchId(1),
                    phase,
                    pos,
                    force: None,
                });
                if phase != egui::TouchPhase::End {
                    events.push(egui::Event::PointerMoved(pos));
                }
                if phase != egui::TouchPhase::Move {
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: phase == egui::TouchPhase::Start,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                if phase == egui::TouchPhase::End {
                    events.push(egui::Event::PointerGone);
                }
            }
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(360.0, 640.0),
                    )),
                    time: Some(step as f64 / 60.0),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let layout = layout_book(
                        ui,
                        &page,
                        &textures,
                        336.0,
                        18.0,
                        egui::Color32::BLACK,
                        false,
                    );
                    text_rect = egui::Rect::from_min_size(
                        egui::pos2(
                            ui.cursor().left()
                                + (ui.available_width() - layout.width) * 0.5
                                + PAPER_MARGIN,
                            ui.cursor().top() + PAPER_GAP + PAPER_MARGIN,
                        ),
                        layout.pages[0].pieces[0].size,
                    );
                    paint_book(
                        ui,
                        &layout,
                        &mut page,
                        &mut textures,
                        "synthetic.epub",
                        0,
                        true,
                        crate::ui_kit::chrome(false),
                    );
                },
            );
            for command in &output.platform_output.commands {
                if let egui::OutputCommand::TextSelectionSettled(text) = command {
                    selected = Some(text.clone());
                }
            }
            output.textures_delta.clear();
        }
        let selected = selected.expect("finger drag settles a selection after Android release");
        assert!(!selected.trim().is_empty());
        assert!("Morning light makes reading easy.".contains(selected.trim()));
    }
}
