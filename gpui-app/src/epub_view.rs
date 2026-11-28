//! Native GPUI adapter for the shared, read-only EPUB document model.
use crate::{
    components as ui,
    components::ButtonVariant,
    epub_document as model,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use std::{
    cell::Cell,
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

actions!(epub_view, [ExitReading]);
pub struct Changed;
impl EventEmitter<Changed> for EpubView {}

#[derive(Debug)]
pub struct RenderPage {
    page: model::Page,
    images: HashMap<usize, (Arc<RenderImage>, (f32, f32))>,
}
impl RenderPage {
    fn prepare(mut page: model::Page) -> Self {
        let mut images = HashMap::new();
        for (index, block) in page.blocks.iter_mut().enumerate() {
            if let model::Block::Image { pixels, .. } = block
                && let Some(mut pixels) = pixels.take()
            {
                let dimensions = (pixels.width() as f32, pixels.height() as f32);
                for pixel in pixels.pixels_mut() {
                    pixel.0.swap(0, 2);
                }
                images.insert(
                    index,
                    (
                        Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
                        dimensions,
                    ),
                );
            }
        }
        Self { page, images }
    }
}
#[derive(Debug)]
pub struct OpenedBook {
    book: Arc<model::Book>,
    page: Arc<RenderPage>,
}
impl OpenedBook {
    /// Called by the host's file worker, including pixel conversion.
    pub fn open(path: &Path) -> Result<Self, String> {
        let (book, page) = model::load_book(path)?;
        Ok(Self {
            book: Arc::new(book),
            page: Arc::new(RenderPage::prepare(page)),
        })
    }
}

pub struct EpubView {
    path: PathBuf,
    book: Arc<model::Book>,
    page: Arc<RenderPage>,
    chapter: usize,
    loading: bool,
    generation: u64,
    error: Option<String>,
    dark: bool,
    zoom: f32,
    text_size: f32,
    contents: bool,
    was_narrow: bool,
    fullscreen: bool,
    restore_contents: bool,
    restore_fullscreen: bool,
    help: bool,
    settings: Option<bool>,
    slider_bounds: [Rc<Cell<Bounds<Pixels>>>; 2],
    slider_focus: [FocusHandle; 2],
    dragging: Option<bool>,
    focus: FocusHandle,
    toc_focus: Vec<FocusHandle>,
    scroll: ScrollHandle,
    toc_scroll: ScrollHandle,
    viewport: Size<Pixels>,
    measured_scroll: Option<(Point<Pixels>, Size<Pixels>)>,
    jump: Option<usize>,
}
impl EpubView {
    pub fn new(path: PathBuf, opened: Arc<OpenedBook>, dark: bool, cx: &mut Context<Self>) -> Self {
        cx.bind_keys([KeyBinding::new("escape", ExitReading, Some("EpubView"))]);
        Self {
            path,
            book: opened.book.clone(),
            page: opened.page.clone(),
            chapter: 0,
            loading: false,
            generation: 0,
            error: None,
            dark,
            zoom: 1.0,
            text_size: 18.0,
            contents: true,
            was_narrow: false,
            fullscreen: false,
            restore_contents: true,
            restore_fullscreen: false,
            help: false,
            settings: None,
            slider_bounds: std::array::from_fn(|_| Rc::new(Cell::new(Bounds::default()))),
            slider_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true).tab_index(0)),
            dragging: None,
            focus: cx.focus_handle().tab_stop(true).tab_index(0),
            toc_focus: opened
                .book
                .toc
                .iter()
                .map(|_| cx.focus_handle().tab_stop(true).tab_index(0))
                .collect(),
            scroll: ScrollHandle::new(),
            toc_scroll: ScrollHandle::new(),
            viewport: size(scaled(600.0), scaled(500.0)),
            measured_scroll: None,
            jump: None,
        }
    }
    pub fn fullscreen(&self) -> bool {
        self.fullscreen
    }
    pub fn focus(&self, window: &mut Window) {
        window.focus(&self.focus);
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            cx.notify();
        }
    }
    pub fn set_fullscreen(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if enabled == self.fullscreen {
            return;
        }
        if enabled {
            self.restore_fullscreen = window.is_fullscreen();
            self.restore_contents = self.contents;
            self.contents = false;
        } else {
            self.contents = self.restore_contents;
        }
        self.fullscreen = enabled;
        if window.is_fullscreen() != (enabled || self.restore_fullscreen) {
            window.toggle_fullscreen();
        }
        window.focus(&self.focus);
        cx.emit(Changed);
        cx.notify();
    }
    fn go(&mut self, chapter: usize, anchor: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.loading || chapter >= self.book.chapters.len() {
            return;
        }
        window.focus(&self.focus);
        if f32::from(window.viewport_size().width) < 850.0 {
            self.contents = false;
        }
        if chapter == self.chapter && !self.loading {
            self.jump = self.page.page.anchors.get(&anchor).copied();
            if self.jump.is_none() {
                self.scroll.set_offset(point(px(0.0), px(0.0)));
            }
            cx.notify();
            return;
        }
        self.generation += 1;
        let generation = self.generation;
        self.loading = true;
        self.error = None;
        let path = self.path.clone();
        let section = self.book.chapters[chapter].path.clone();
        let task = cx.background_executor().spawn(async move {
            model::archive(&path)
                .and_then(|mut zip| model::load_page(&mut zip, &section))
                .map(RenderPage::prepare)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if generation != this.generation {
                    return;
                }
                this.loading = false;
                match result {
                    Ok(page) => {
                        this.chapter = chapter;
                        this.jump = page.page.anchors.get(&anchor).copied();
                        this.page = Arc::new(page);
                        this.scroll = ScrollHandle::new();
                    }
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn pagination(&self) -> (usize, usize, f32) {
        let height = f32::from(self.viewport.height).max(1.0);
        let max = f32::from(self.scroll.max_offset().height).max(0.0);
        let offset = -f32::from(self.scroll.offset().y);
        let count = ((max + height) / height).ceil().max(1.0) as usize;
        let page = if max <= 1.0 {
            1
        } else if offset >= max - 1.0 {
            count
        } else {
            (offset / height).floor().max(0.0) as usize + 1
        };
        (
            page.min(count),
            count,
            if max > 1.0 && offset <= 0.0 {
                0.0
            } else if max > 1.0 {
                (100.0 * offset / max).clamp(0.0, 100.0)
            } else {
                100.0
            },
        )
    }
    pub fn inspect(&self) -> serde_json::Value {
        let (page, count, progress) = self.pagination();
        serde_json::json!({"path":self.path,"title":self.book.title,"readOnly":true,"chapter":self.chapter+1,
            "chapterCount":self.book.chapters.len(),"page":page,"pageCount":count,"progress":progress,
            "zoom":self.zoom,"textSize":self.text_size,"fullscreen":self.fullscreen,"contentsVisible":self.contents,
            "scrollX":-f32::from(self.scroll.offset().x),"scrollMaxX":f32::from(self.scroll.max_offset().width),
            "scrollY":-f32::from(self.scroll.offset().y),"scrollMax":f32::from(self.scroll.max_offset().height),
            "contentsScrollY":-f32::from(self.toc_scroll.offset().y),"loading":self.loading,"error":self.error})
    }
    fn fit(&mut self, cx: &mut Context<Self>) {
        self.zoom = 1.0;
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        cx.notify();
    }
    fn open_settings(&mut self, text: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.settings = if self.settings == Some(text) {
            None
        } else {
            Some(text)
        };
        window.focus(if self.settings.is_some() {
            &self.slider_focus[text as usize]
        } else {
            &self.focus
        });
        cx.notify();
    }
    fn move_slider(&mut self, text: bool, x: Pixels, cx: &mut Context<Self>) {
        let bounds = self.slider_bounds[text as usize].get();
        let ratio = (f32::from(x - bounds.origin.x) / f32::from(bounds.size.width).max(1.0))
            .clamp(0.0, 1.0);
        if text {
            self.text_size = (12.0 + ratio * 20.0).round();
        } else {
            self.zoom = ((0.5 + ratio * 2.5) * 100.0).round() / 100.0;
        }
        cx.notify();
    }
    fn slider(&self, text: bool, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let bounds = self.slider_bounds[text as usize].clone();
        let focus = self.slider_focus[text as usize].clone();
        let ratio = if text {
            (self.text_size - 12.0) / 20.0
        } else {
            (self.zoom - 0.5) / 2.5
        };
        div()
            .id(("epub-range", text as usize))
            .tab_index(0)
            .track_focus(&focus)
            .w(scaled(200.0))
            .h(scaled(30.0))
            .border_1()
            .border_color(p.surface)
            .focus(move |s| s.border_color(p.accent))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, w, cx| {
                    w.focus(&this.slider_focus[text as usize]);
                    this.dragging = Some(text);
                    this.move_slider(text, event.position.x, cx);
                    cx.stop_propagation();
                }),
            )
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let value = if text {
                    &mut this.text_size
                } else {
                    &mut this.zoom
                };
                let (min, max, step) = if text {
                    (12.0, 32.0, 1.0)
                } else {
                    (0.5, 3.0, 0.1)
                };
                match event.keystroke.key.as_str() {
                    "left" | "down" => *value = (*value - step).max(min),
                    "right" | "up" => *value = (*value + step).min(max),
                    "home" => *value = min,
                    "end" => *value = max,
                    _ => return,
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                canvas(
                    move |rect, _, _| bounds.set(rect),
                    move |rect, (), w, _| {
                        let bar = Bounds::new(
                            point(rect.left(), rect.center().y - scaled(2.0)),
                            size(rect.size.width, scaled(4.0)),
                        );
                        w.paint_quad(fill(bar, p.line));
                        w.paint_quad(fill(
                            Bounds::new(bar.origin, size(bar.size.width * ratio, bar.size.height)),
                            p.accent,
                        ));
                        let x = rect.left() + (rect.size.width - scaled(10.0)) * ratio;
                        w.paint_quad(fill(
                            Bounds::new(
                                point(x, rect.center().y - scaled(7.0)),
                                size(scaled(10.0), scaled(14.0)),
                            ),
                            p.accent,
                        ));
                    },
                )
                .size_full(),
            )
    }
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.platform || event.keystroke.modifiers.control {
            return;
        }
        let key = event.keystroke.key.as_str();
        if std::env::var_os("POLYMATH_GPUI_KEY_DIAGNOSTICS").is_some()
            && matches!(key, "pagedown" | "pageup" | "home" | "end" | "f6")
        {
            eprintln!(
                "epub-navigation key={key} reading_focus={} offset={:?}",
                self.focus.is_focused(window),
                self.scroll.offset()
            );
        }
        let toc = self.toc_focus.iter().position(|f| f.is_focused(window));
        if key == "f6" {
            if toc.is_some() {
                window.focus(&self.focus);
            } else if !self.toc_focus.is_empty() {
                self.contents = true;
                let index = self
                    .book
                    .toc
                    .iter()
                    .position(|t| t.chapter == self.chapter)
                    .unwrap_or(0);
                window.focus(&self.toc_focus[index]);
                self.toc_scroll.scroll_to_item(index);
            }
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if let Some(index) = toc {
            let target = match key {
                "down" => Some((index + 1).min(self.toc_focus.len() - 1)),
                "up" => Some(index.saturating_sub(1)),
                "home" => Some(0),
                "end" => Some(self.toc_focus.len() - 1),
                "pagedown" => Some((index + 8).min(self.toc_focus.len() - 1)),
                "pageup" => Some(index.saturating_sub(8)),
                _ => None,
            };
            if let Some(target) = target {
                window.focus(&self.toc_focus[target]);
                self.toc_scroll.scroll_to_item(target);
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }
        if !self.focus.is_focused(window) {
            return;
        }
        let mut offset = self.scroll.offset();
        let page = f32::from(self.viewport.height) * 0.85;
        match key {
            "down" => offset.y -= scaled(48.0),
            "up" => offset.y += scaled(48.0),
            "pagedown" => offset.y -= px(page),
            "pageup" => offset.y += px(page),
            "space" => {
                offset.y += px(if event.keystroke.modifiers.shift {
                    page
                } else {
                    -page
                })
            }
            "home" => offset.y = px(0.0),
            "end" => offset.y = -self.scroll.max_offset().height,
            "left" if self.chapter > 0 => {
                self.go(self.chapter - 1, String::new(), window, cx);
                return;
            }
            "right" => {
                self.go(self.chapter + 1, String::new(), window, cx);
                return;
            }
            "+" | "=" => self.zoom = (self.zoom + 0.1).min(3.0),
            "-" => self.zoom = (self.zoom - 0.1).max(0.5),
            "0" => {
                self.fit(cx);
                return;
            }
            "f" => {
                self.set_fullscreen(!self.fullscreen, window, cx);
                return;
            }
            "c" => self.contents = !self.contents,
            _ => return,
        }
        self.scroll.set_offset(offset);
        cx.stop_propagation();
        cx.notify();
    }
}

impl Render for EpubView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        let narrow = f32::from(window.viewport_size().width) < 850.0;
        if narrow && !self.was_narrow {
            self.contents = false;
        }
        self.was_narrow = narrow;
        let mut toolbar = ui::toolbar(p).flex_wrap().gap(scaled(4.0)).child(
            ui::button(
                "epub-contents",
                "Contents",
                p,
                if self.contents {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                },
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.contents = !this.contents;
                cx.notify();
            })),
        );
        toolbar = toolbar
            .child(if self.chapter > 0 && !self.loading {
                ui::button("epub-previous", "Previous", p, ButtonVariant::Ghost)
                    .on_click(
                        cx.listener(|this, _, w, cx| {
                            this.go(this.chapter - 1, String::new(), w, cx)
                        }),
                    )
                    .into_any_element()
            } else {
                ui::disabled_button("Previous", p).into_any_element()
            })
            .child(ui::caption(
                format!("{} / {}", self.chapter + 1, self.book.chapters.len()),
                p,
            ))
            .child(
                if self.chapter + 1 < self.book.chapters.len() && !self.loading {
                    ui::button("epub-next", "Next", p, ButtonVariant::Ghost)
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.go(this.chapter + 1, String::new(), w, cx)
                        }))
                        .into_any_element()
                } else {
                    ui::disabled_button("Next", p).into_any_element()
                },
            )
            .when(!narrow, |toolbar| {
                toolbar
                    .child(
                        ui::button("epub-minus", "−", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.zoom = (this.zoom - 0.1).max(0.5);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        ui::button(
                            "epub-zoom",
                            format!("{:.0}%", self.zoom * 100.0),
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, w, cx| this.open_settings(false, w, cx))),
                    )
                    .child(
                        ui::button("epub-plus", "+", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.zoom = (this.zoom + 0.1).min(3.0);
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        ui::button("epub-fit", "Fit to page", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.fit(cx))),
                    )
                    .child(
                        ui::button(
                            "epub-fullscreen",
                            if self.fullscreen {
                                "Exit fullscreen"
                            } else {
                                "Fullscreen"
                            },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.set_fullscreen(!this.fullscreen, w, cx)
                        })),
                    )
            })
            .when(narrow, |toolbar| {
                toolbar.child(
                    ui::button("epub-view", "View", p, ButtonVariant::Ghost)
                        .on_click(cx.listener(|this, _, w, cx| this.open_settings(false, w, cx))),
                )
            })
            .child(
                ui::button("epub-text-size", "Text size", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, w, cx| this.open_settings(true, w, cx))),
            )
            .child(
                ui::button("epub-keys", "Keys", p, ButtonVariant::Ghost).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.help = !this.help;
                        cx.notify();
                    },
                )),
            );
        let settings = self.settings.map(|text| {
            ui::toolbar(p)
                .flex_wrap()
                .gap(scaled(10.0))
                .child(ui::caption(
                    if text {
                        format!("Reading text: {:.0} pt", self.text_size)
                    } else {
                        format!("Page zoom: {:.0}%", self.zoom * 100.0)
                    },
                    p,
                ))
                .child(self.slider(text, p, cx))
                .child(
                    ui::button(
                        "epub-reset",
                        if text {
                            "Reset to 18 pt"
                        } else {
                            "Fit to page"
                        },
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if text {
                            this.text_size = 18.0;
                        } else {
                            this.fit(cx);
                        }
                        cx.notify();
                    })),
                )
                .when(narrow && !text, |row| {
                    row.child(
                        ui::button(
                            "epub-view-fullscreen",
                            if self.fullscreen {
                                "Exit fullscreen"
                            } else {
                                "Fullscreen"
                            },
                            p,
                            ButtonVariant::Ghost,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.settings = None;
                            this.set_fullscreen(!this.fullscreen, w, cx);
                        })),
                    )
                })
                .child(
                    ui::button("epub-close-settings", "Done", p, ButtonVariant::Ghost).on_click(
                        cx.listener(|this, _, w, cx| {
                            this.settings = None;
                            w.focus(&this.focus);
                            cx.notify();
                        }),
                    ),
                )
        });
        let image_only = !self.page.page.blocks.is_empty()
            && self
                .page
                .page
                .blocks
                .iter()
                .all(|b| matches!(b, model::Block::Image { .. }));
        let viewport_width = f32::from(self.viewport.width).max(100.0);
        let viewport_height = f32::from(self.viewport.height).max(100.0);
        let font_size = self.text_size * self.zoom;
        let column_width = (f32::from(scaled(font_size * 36.0 + 64.0)))
            .min(f32::from(scaled(760.0)))
            .min((viewport_width - f32::from(scaled(32.0))).max(80.0));
        let rows = self
            .page
            .page
            .blocks
            .iter()
            .enumerate()
            .map(|(index, block)| {
                let mut row_width = viewport_width;
                let body = match block {
                    model::Block::Text { spans, heading } => {
                        let mut text = String::new();
                        let mut highlights = Vec::new();
                        for span in spans {
                            let start = text.len();
                            text.push_str(&span.text);
                            highlights.push((
                                start..text.len(),
                                HighlightStyle {
                                    font_weight: (span.bold || *heading > 0)
                                        .then_some(FontWeight::BOLD),
                                    font_style: span.italic.then_some(FontStyle::Italic),
                                    ..Default::default()
                                },
                            ));
                        }
                        let factor = match heading {
                            1 => 1.6,
                            2 => 1.3,
                            3 => 1.12,
                            _ => 1.0,
                        };
                        div()
                            .w(px(column_width))
                            .min_w_0()
                            .flex_shrink_0()
                            .bg(p.surface)
                            .px(scaled(if narrow { 18.0 } else { 32.0 }))
                            .pb(scaled(14.0))
                            .text_size(scaled(font_size * factor))
                            .line_height(scaled(font_size * factor * 1.6))
                            .child(StyledText::new(text).with_highlights(highlights))
                            .into_any_element()
                    }
                    model::Block::Image { alt, .. } => {
                        if let Some((image, (width, height))) = self.page.images.get(&index) {
                            let factor = if image_only {
                                ((viewport_width - f32::from(scaled(32.0))) / width)
                                    .min((viewport_height - f32::from(scaled(56.0))) / height)
                                    .max(0.01)
                                    * self.zoom
                            } else {
                                (column_width / width).min(1.0)
                            };
                            row_width = row_width.max(width * factor + f32::from(scaled(32.0)));
                            div()
                                .flex_shrink_0()
                                .w(px(width * factor))
                                .h(px(height * factor))
                                .child(
                                    img(image.clone())
                                        .size_full()
                                        .object_fit(ObjectFit::Contain),
                                )
                                .into_any_element()
                        } else {
                            div()
                                .p(scaled(16.0))
                                .text_color(p.muted)
                                .child(alt.clone())
                                .into_any_element()
                        }
                    }
                };
                div()
                    .id(("epub-block", index))
                    .flex()
                    .justify_center()
                    .w(px(row_width))
                    .flex_shrink_0()
                    .child(body)
            })
            .collect::<Vec<_>>();
        let owner = cx.weak_entity();
        let page = div()
            .id("epub-reading")
            .tab_index(0)
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .border_1()
            .border_color(p.canvas)
            .focus(move |s| s.border_color(p.accent))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, _| w.focus(&this.focus)),
            )
            .on_scroll_wheel(cx.listener(|_, _, w, cx| {
                let owner = cx.weak_entity();
                w.on_next_frame(move |_, cx| {
                    let _ = owner.update(cx, |_, cx| cx.notify());
                });
            }))
            .child(div().h(scaled(20.0)).flex_shrink_0())
            .children(rows)
            .child(div().h(scaled(24.0)).flex_shrink_0());
        let page = div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(page)
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let refresh = owner
                            .update(cx, |this, _| {
                                let mut changed = false;
                                let size = bounds.size;
                                let geometry = (this.scroll.offset(), this.scroll.max_offset());
                                if this.measured_scroll != Some(geometry) {
                                    this.measured_scroll = Some(geometry);
                                    changed = true;
                                }
                                if size.width > px(0.0)
                                    && size.height > px(0.0)
                                    && this.viewport != size
                                {
                                    this.viewport = size;
                                    changed = true;
                                }
                                if let Some(index) = this.jump.take() {
                                    this.scroll.scroll_to_top_of_item(index + 1);
                                    changed = true;
                                }
                                changed
                            })
                            .unwrap_or(false);
                        // Invalidate after this paint completes, so its cached footer
                        // is replaced using the new scroll geometry on the next frame.
                        if refresh {
                            let owner = owner.clone();
                            window.on_next_frame(move |_, cx| {
                                let _ = owner.update(cx, |_, cx| cx.notify());
                            });
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        let mut body = div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden();
        let mut sidebar = None;
        if self.contents {
            let entries = self.book.toc.iter().enumerate().map(|(index, entry)| {
                let chapter = entry.chapter;
                let anchor = entry.anchor.clone();
                ui::button(
                    ("epub-toc", index),
                    "",
                    p,
                    if chapter == self.chapter {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .track_focus(&self.toc_focus[index])
                .w_full()
                .h_auto()
                .min_h(scaled(32.0))
                .py(scaled(6.0))
                .justify_start()
                .child(
                    div()
                        .min_w_0()
                        .w_full()
                        .text_size(scaled(13.0))
                        .child(entry.title.clone()),
                )
                .on_click(
                    cx.listener(move |this, _, w, cx| this.go(chapter, anchor.clone(), w, cx)),
                )
            });
            sidebar = Some(
                div()
                    .flex()
                    .flex_col()
                    .w(scaled(216.0))
                    .flex_shrink_0()
                    .min_h_0()
                    .border_r_1()
                    .border_color(p.line)
                    .p(scaled(12.0))
                    .gap(scaled(10.0))
                    .child(
                        div()
                            .text_size(scaled(14.0))
                            .font_weight(FontWeight::BOLD)
                            .child(self.book.title.clone()),
                    )
                    .child(ui::caption(self.book.author.clone(), p))
                    .child(
                        div()
                            .id("epub-toc-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.toc_scroll)
                            .children(entries),
                    ),
            );
        }
        body = if narrow {
            body.child(page).children(sidebar.map(|pane| {
                pane.absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .bg(p.surface)
                    .occlude()
            }))
        } else {
            body.children(sidebar).child(page)
        };
        let (page, pages, progress) = self.pagination();
        div().key_context("EpubView").flex().flex_col().size_full().min_h_0().min_w_0().overflow_hidden().bg(p.canvas).text_color(p.ink)
            .on_key_down(cx.listener(Self::key))
            .on_action(cx.listener(|this,_:&ExitReading,w,cx| {
                if this.settings.is_some() {this.settings=None;w.focus(&this.focus);cx.notify();}
                else if this.help {this.help=false;cx.notify();}
                else if this.fullscreen {this.set_fullscreen(false,w,cx);}
                else if this.was_narrow && this.contents {this.contents=false;w.focus(&this.focus);cx.notify();}
                else {cx.propagate();}
            }))
            .on_mouse_move(cx.listener(|this,event:&MouseMoveEvent,_,cx| {
                if let Some(text)=this.dragging { if event.pressed_button==Some(MouseButton::Left) { this.move_slider(text,event.position.x,cx); } else {this.dragging=None;} }
            }))
            .on_mouse_up(MouseButton::Left,cx.listener(|this,_,_,_|this.dragging=None))
            .on_mouse_up_out(MouseButton::Left,cx.listener(|this,_,_,_|this.dragging=None))
            .child(toolbar)
            .children(settings)
            .when(self.help,|root|root.child(div().p(scaled(12.0)).bg(p.surface).child("↑/↓ Scroll · Space / Shift+Space or Page Up/Down · Home/End · ←/→ Sections · +/− Zoom · 0 Fit · F Fullscreen · Esc Exit · C Contents · F6 Reading/contents · Tab Controls · Enter Activate")))
            .when(self.loading,|root|root.child(ui::caption("Loading…",p)))
            .children(self.error.as_ref().map(|e|div().p(scaled(12.0)).text_color(p.danger).child(e.clone())))
            .child(body)
            .child(div().flex_shrink_0().border_t_1().border_color(p.line).px(scaled(14.0)).py(scaled(6.0)).text_size(scaled(11.0)).text_color(p.muted)
                .child(format!("Page {page} of {pages} · Section {} of {} · {progress:.0}%",self.chapter+1,self.book.chapters.len())))
    }
}
