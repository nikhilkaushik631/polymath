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
        if chapter == self.chapter {
            self.jump = Some(self.page.anchors.get(&anchor).copied().unwrap_or(0));
            self.focus_page = true;
            return;
        }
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
                    let chapter_width = (ui.available_width() - 178.0).max(48.0);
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
                                egui::Button::new(format!(
                                    "Chapter {} / {}",
                                    self.chapter + 1,
                                    count
                                ))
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
                                    .size(11.0)
                                    .color(p.muted),
                            ).on_hover_text("Screen-based pages within this section. Counts change with zoom, text size and window size.");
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
                let mut scroll = egui::ScrollArea::new([image_only && self.zoom > 1.0, true]).id_salt(("epub-page", &self.path, self.chapter))
                    .auto_shrink([false, false]).max_height(viewport.height()).animated(false)
                    .scroll_bar_visibility(if crate::mobile::enabled(&ctx) { egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded }
                        else { egui::scroll_area::ScrollBarVisibility::AlwaysVisible });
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
                if page_response.has_focus() {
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
                    ui.checkbox(&mut self.touch_select, "Select text instead of scrolling");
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
        serde_json::json!({"path": self.path, "readOnly": true, "loading": self.pending.is_some(), "title": self.book.as_ref().map(|b| &b.title), "chapter": self.chapter + 1, "chapterCount": self.book.as_ref().map(|b| b.chapters.len()), "error": self.error, "scrollY": self.scroll_y, "scrollMax": self.scroll_max, "contentsVisible": self.contents, "contentsScrollY": self.toc_scroll_y, "textSize": self.text_size, "keyboardFocus": self.keyboard_focus, "zoom": self.zoom, "fullscreen": self.fullscreen, "page": page, "pageCount": page_count})
    }
}
