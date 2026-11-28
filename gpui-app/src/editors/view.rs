#[path = "sheets_canvas.rs"]
mod sheets_canvas;
#[path = "slides_canvas.rs"]
mod slides_canvas;
#[path = "slides_input.rs"]
mod slides_input;
#[path = "slides_media_host.rs"]
mod slides_media_host;
#[path = "writer_borders.rs"]
mod writer_borders;
#[path = "writer_canvas.rs"]
mod writer_canvas;
#[path = "writer_chrome.rs"]
mod writer_chrome;
#[path = "writer_columns.rs"]
mod writer_columns;
#[path = "writer_controls.rs"]
mod writer_controls;
#[path = "writer_display.rs"]
mod writer_display;
#[path = "writer_equation.rs"]
mod writer_equation;
#[path = "writer_field.rs"]
mod writer_field;
#[path = "writer_find.rs"]
mod writer_find;
#[path = "writer_font_dialog.rs"]
mod writer_font_dialog;
#[path = "writer_links.rs"]
mod writer_links;
#[path = "writer_mailings.rs"]
mod writer_mailings;
#[path = "writer_objects.rs"]
mod writer_objects;
#[path = "writer_page_setup.rs"]
mod writer_page_setup;
#[path = "writer_pages.rs"]
mod writer_pages;
#[path = "writer_paragraph.rs"]
mod writer_paragraph;
#[path = "writer_replacement.rs"]
mod writer_replacement;
#[path = "writer_style_preview.rs"]
mod writer_style_preview;
#[path = "writer_styles.rs"]
mod writer_styles;
#[path = "writer_styles_pane.rs"]
mod writer_styles_pane;
#[path = "writer_symbol.rs"]
mod writer_symbol;
#[path = "writer_table_properties.rs"]
mod writer_table_properties;
#[path = "writer_tabs.rs"]
mod writer_tabs;
use super::{
    input::{Changed, SelectionChanged, Submitted, TextInput},
    sheets::SheetsEditor,
    slides::SlidesEditor,
    writer::WriterEditor,
};
use crate::{
    components::{ButtonVariant, button},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

actions!(
    polymath_editor,
    [EditorUndo, EditorRedo, EditorSave, EditorSaveAs]
);
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-z", EditorUndo, Some("PolymathEditor")),
        KeyBinding::new("cmd-shift-z", EditorRedo, Some("PolymathEditor")),
        KeyBinding::new("cmd-s", EditorSave, Some("PolymathEditor")),
        KeyBinding::new("cmd-shift-s", EditorSaveAs, Some("PolymathEditor")),
    ]);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EditorKind {
    Writer,
    Sheets,
    Slides,
}
#[derive(Clone, Copy)]
pub enum EditorRequested {
    New(EditorKind),
    Open,
}
impl EventEmitter<EditorRequested> for EditorView {}
enum Engine {
    Writer(WriterEditor),
    Sheets(SheetsEditor),
    Slides(SlidesEditor),
}
/// One view owns one engine session; retaining the Entity retains undo history.
pub struct EditorView {
    engine: Engine,
    kind: EditorKind,
    dark: bool,
    input: Entity<TextInput>,
    subscriptions: Vec<Subscription>,
    paragraph: usize,
    cell: String,
    status: String,
    preview: Option<Arc<RenderImage>>,
    page: usize,
    pages: usize,
    rendering: bool,
    render_again: bool,
    draft: bool,
    input_target: String,
    saving: bool,
    shape: Option<u64>,
    focus_revision: u64,
    writer_layout: Option<Arc<wordcraft_engine::layout::DocLayout>>,
    writer_pages: writer_pages::PageState,
    writer_bounds: std::rc::Rc<std::cell::Cell<Bounds<Pixels>>>,
    writer_focus: FocusHandle,
    writer_marked: Option<std::ops::Range<usize>>,
    writer_math_mark: Option<writer_equation::Composition>,
    writer_drag: bool,
    writer_object_drag: Option<writer_objects::ObjectDrag>,
    writer_ink: Vec<[f32; 2]>,
    writer_autosave_path: Option<PathBuf>,
    writer_observed_revision: u64,
    writer_last_edit: std::time::Instant,
    ribbon_tab: String,
    writer_font: Entity<TextInput>,
    writer_size: Entity<TextInput>,
    writer_search: Entity<TextInput>,
    writer_after_save: Option<writer_replacement::PendingWriterAction>,
    writer_styles: writer_styles_pane::StylesUi,
    writer_popup: Option<writer_controls::WriterPopup>,
    writer_recent_symbols: Vec<writer_symbol::RecentSymbol>,
    writer_popup_refocus: bool,
    writer_form_subscriptions: Vec<Subscription>,
    sheet_ui: sheets_canvas::SheetsUi,
    slides_ui: slides_canvas::SlidesUi,
    slides_tab: usize,
    slides_zoom: f32,
    slides_bounds: Bounds<Pixels>,
    slides_drag: Option<Point<Pixels>>,
}
impl EditorView {
    pub fn new(kind: EditorKind, dark: bool, cx: &mut Context<Self>) -> Result<Self, String> {
        let engine = match kind {
            EditorKind::Writer => Engine::Writer(WriterEditor::new_document()),
            EditorKind::Sheets => Engine::Sheets(SheetsEditor::new_document()),
            EditorKind::Slides => Engine::Slides(SlidesEditor::new_document()?),
        };
        Ok(Self::with_engine(engine, kind, dark, cx))
    }
    /// Parsing should be done on a worker before using from_writer/from_sheets/from_slides.
    pub fn open(
        path: &Path,
        kind: EditorKind,
        dark: bool,
        cx: &mut Context<Self>,
    ) -> Result<Self, String> {
        let engine = match kind {
            EditorKind::Writer => Engine::Writer(WriterEditor::open(path)?),
            EditorKind::Sheets => Engine::Sheets(SheetsEditor::open(path)?),
            EditorKind::Slides => Engine::Slides(SlidesEditor::open(path)?),
        };
        Ok(Self::with_engine(engine, kind, dark, cx))
    }
    pub fn from_writer(editor: WriterEditor, dark: bool, cx: &mut Context<Self>) -> Self {
        Self::with_engine(Engine::Writer(editor), EditorKind::Writer, dark, cx)
    }
    pub fn from_sheets(editor: SheetsEditor, dark: bool, cx: &mut Context<Self>) -> Self {
        Self::with_engine(Engine::Sheets(editor), EditorKind::Sheets, dark, cx)
    }
    pub fn from_slides(editor: SlidesEditor, dark: bool, cx: &mut Context<Self>) -> Self {
        Self::with_engine(Engine::Slides(editor), EditorKind::Slides, dark, cx)
    }
    fn with_engine(engine: Engine, kind: EditorKind, dark: bool, cx: &mut Context<Self>) -> Self {
        writer_canvas::bind_keys(cx);
        let input = cx.new(|cx| TextInput::new("", dark, cx));
        let writer_font = cx.new(|cx| TextInput::new("Aptos", dark, cx));
        let writer_size = cx.new(|cx| TextInput::new("12", dark, cx));
        let writer_search = cx.new(|cx| {
            let mut input = TextInput::new("", dark, cx);
            input.set_placeholder("Search commands and help", cx);
            input
        });
        let subscriptions = vec![
            cx.subscribe(&writer_search, |this, input, _: &Changed, cx| {
                let query = input.read(cx).text().to_owned();
                this.writer_command_search(&query, cx);
            }),
            cx.subscribe(&writer_font, |this, input, _: &Submitted, cx| {
                let name = input.read(cx).text().trim().to_owned();
                if !name.is_empty() {
                    this.command("format.font", json!({"name":name}), cx);
                }
            }),
            cx.subscribe(&writer_size, |this, input, _: &Submitted, cx| {
                match input.read(cx).text().trim().parse::<f32>() {
                    Ok(size) if size.is_finite() && (1.0..=1638.0).contains(&size) => {
                        this.command("format.size", json!({"size":size}), cx)
                    }
                    _ => {
                        this.status = "Enter a font size from 1 to 1638 points".into();
                        cx.notify();
                    }
                }
            }),
            cx.subscribe(&input, |this, _, ev: &SelectionChanged, cx| {
                this.focus_revision = this.focus_revision.wrapping_add(1);
                if let Engine::Writer(e) = &mut this.engine {
                    if let Err(error) = e.select(
                        wordcraft_engine::doc::Pos::body(this.paragraph, ev.range.start),
                        wordcraft_engine::doc::Pos::body(this.paragraph, ev.range.end),
                    ) {
                        this.status = error;
                    }
                }
                cx.notify();
            }),
            cx.subscribe(&input, |this, _, ev: &Changed, cx| {
                this.focus_revision = this.focus_revision.wrapping_add(1);
                if let Engine::Writer(editor) = &mut this.engine {
                    let result = editor
                        .select(
                            wordcraft_engine::doc::Pos::body(this.paragraph, ev.range.start),
                            wordcraft_engine::doc::Pos::body(this.paragraph, ev.range.end),
                        )
                        .and_then(|_| editor.insert(&ev.text));
                    if let Err(error) = result {
                        this.status = error;
                    }
                }
                if this.kind != EditorKind::Writer {
                    this.draft = true;
                }
                this.render_document(cx);
                cx.notify();
            }),
            cx.subscribe(&input, |this, _, _: &Submitted, cx| {
                if this.kind == EditorKind::Sheets {
                    this.sheet_submitted(cx);
                } else {
                    this.apply(cx);
                }
            }),
        ];
        let mut view = Self {
            engine,
            kind,
            dark,
            input,
            subscriptions,
            paragraph: 0,
            cell: "A1".into(),
            status: String::new(),
            preview: None,
            page: 0,
            pages: 1,
            rendering: false,
            render_again: false,
            draft: false,
            input_target: String::new(),
            saving: false,
            shape: None,
            focus_revision: 1,
            writer_layout: None,
            writer_pages: Default::default(),
            writer_bounds: Default::default(),
            writer_focus: cx.focus_handle(),
            writer_marked: None,
            writer_math_mark: None,
            writer_drag: false,
            writer_object_drag: None,
            writer_ink: Vec::new(),
            writer_autosave_path: None,
            writer_observed_revision: 0,
            writer_last_edit: std::time::Instant::now(),
            ribbon_tab: "Home".into(),
            writer_font,
            writer_size,
            writer_search,
            writer_after_save: None,
            writer_styles: Default::default(),
            writer_popup: None,
            writer_recent_symbols: Vec::new(),
            writer_popup_refocus: false,
            writer_form_subscriptions: Vec::new(),
            sheet_ui: sheets_canvas::SheetsUi::new(dark, cx),
            slides_ui: slides_canvas::SlidesUi::new(dark, cx),
            slides_tab: 0,
            slides_zoom: 1.0,
            slides_bounds: Bounds::default(),
            slides_drag: None,
        };
        if kind == EditorKind::Writer {
            let executor = cx.background_executor().clone();
            cx.spawn(async move |this, cx| {
                loop {
                    executor.timer(std::time::Duration::from_millis(500)).await;
                    if this.update(cx, |v, cx| v.writer_autosave_tick(cx)).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        view.refresh_input(cx);
        view.render_document(cx);
        view
    }
    pub fn has_running_write(&self) -> bool {
        self.saving
    }
    pub fn dirty(&self) -> bool {
        self.saving
            || self.draft
            || self
                .writer_math_mark
                .as_ref()
                .is_some_and(|mark| !mark.text.is_empty())
            || match &self.engine {
                Engine::Writer(e) => e.dirty(),
                Engine::Sheets(e) => e.dirty(),
                Engine::Slides(e) => e.dirty() || self.slides_ui.dirty(),
            }
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        self.input.update(cx, |v, cx| v.set_dark(dark, cx));
        self.writer_font.update(cx, |v, cx| v.set_dark(dark, cx));
        self.writer_size.update(cx, |v, cx| v.set_dark(dark, cx));
        self.writer_search.update(cx, |v, cx| v.set_dark(dark, cx));
        if let Some(popup) = &mut self.writer_popup {
            popup.set_dark(dark, cx);
        }
        self.sheet_ui.set_dark(dark, cx);
        self.slides_ui.set_dark(dark, cx);
        cx.notify();
    }
    fn refresh_input(&mut self, cx: &mut Context<Self>) {
        self.focus_revision = self.focus_revision.wrapping_add(1);
        self.draft = false;
        let target = match &self.engine {
            Engine::Writer(_) => format!("writer:{}", self.paragraph),
            Engine::Sheets(e) => format!(
                "sheets:{}:{}",
                e.session.active().map(|d| d.wb.active_sheet).unwrap_or(0),
                self.cell
            ),
            Engine::Slides(e) => format!(
                "slides:{}:{:?}",
                e.session.doc().map(|d| d.selection.slide).unwrap_or(0),
                self.shape
            ),
        };
        let changed_target = self.input_target != target;
        self.input_target = target;
        let text = match &mut self.engine {
            Engine::Writer(e) => e
                .session
                .doc
                .body
                .get(self.paragraph)
                .and_then(|b| b.as_para())
                .map(|p| p.text.to_string())
                .unwrap_or_default(),
            Engine::Sheets(e) => e
                .cell(&self.cell)
                .ok()
                .and_then(|v| v["input"].as_str().map(str::to_owned))
                .unwrap_or_default(),
            Engine::Slides(e) => self
                .shape
                .and_then(|id| e.command("text.get", json!({"id":id})).ok())
                .and_then(|v| v["text"].as_str().map(str::to_owned))
                .unwrap_or_default(),
        };
        self.input.update(cx, |input, cx| {
            input.set_text(&text, cx);
            if changed_target {
                input.clear_history();
            }
        });
    }
    pub fn focus_token(&self) -> Option<u64> {
        match self.kind {
            EditorKind::Slides if self.shape.is_none() => None,
            _ => Some(self.focus_revision),
        }
    }
    /// Import identity is independent of the engine's safe Save As target.
    /// The engine's current document identity, including untitled results of replacement commands.
    pub fn document_title(&self) -> String {
        self.document_path()
            .and_then(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| match self.kind {
                EditorKind::Writer => "Untitled document".into(),
                EditorKind::Sheets => "Untitled workbook".into(),
                EditorKind::Slides => "Untitled presentation".into(),
            })
    }
    pub fn document_path(&self) -> Option<PathBuf> {
        let path = match &self.engine {
            Engine::Writer(e) => e.session.path.clone(),
            Engine::Sheets(e) => e
                .session
                .active()
                .and_then(|d| d.path.as_ref().map(PathBuf::from))
                .or_else(|| e.source_path.clone()),
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|d| d.path.as_ref().map(PathBuf::from))
                .or_else(|| e.source_path.clone()),
        }?;
        Some(path.canonicalize().unwrap_or(path))
    }
    /// Text of the actual selected range/cell/object, for explicit local services.
    pub fn selected_text(&self) -> String {
        let text = match &self.engine {
            Engine::Writer(e) => e.session.selected_text(),
            Engine::Sheets(e) => e
                .session
                .active()
                .and_then(|d| {
                    let cell = gridcraft_engine::core::CellRef::parse(&self.cell)?;
                    let sheet = d.wb.sheet(d.wb.active_sheet)?;
                    Some(gridcraft_engine::display::cell_text(&d.wb, sheet, cell))
                })
                .unwrap_or_default(),
            Engine::Slides(e) => e
                .session
                .active()
                .and_then(|d| {
                    let id = u32::try_from(self.shape?).ok()?;
                    d.shape(deckcraft_engine::model::ShapeId(id))
                        .and_then(|s| s.text.as_ref())
                        .map(|t| t.text())
                })
                .unwrap_or_default(),
        };
        text.chars().take(100_000).collect()
    }
    /// Bounded text fallback when there is no explicit text selection.
    pub fn readable_text(&self) -> String {
        let mut output = String::new();
        let mut remaining = 100_000usize;
        let mut append = |text: &str| {
            for ch in text.chars().take(remaining) {
                output.push(ch);
                remaining -= 1;
            }
            if remaining > 0 {
                output.push('\n');
                remaining -= 1;
            }
        };
        match &self.engine {
            Engine::Writer(e) => append(&e.text()),
            Engine::Sheets(e) => {
                if let Some(d) = e.session.active() {
                    for sheet in d.wb.sheets.iter().take(100) {
                        append(&sheet.name);
                        for (cell, _) in sheet.cells.iter().take(10_000) {
                            append(&format!(
                                "{}: {}",
                                cell.a1(),
                                gridcraft_engine::display::cell_text(&d.wb, sheet, cell)
                            ));
                        }
                    }
                }
            }
            Engine::Slides(e) => {
                if let Some(d) = e.session.active() {
                    for slide in d.doc.slides.iter().take(1000) {
                        for shape in slide.shapes.iter().take(1000) {
                            if let Some(text) = &shape.text {
                                append(&text.text());
                            }
                        }
                        append(&slide.notes_text());
                    }
                }
            }
        }
        output
    }
    pub fn insert_text(&mut self, text: &str, cx: &mut Context<Self>) -> Result<(), String> {
        if text.len() > 1024 * 1024 {
            return Err("Insertion exceeds 1 MiB".into());
        }
        match &mut self.engine {
            Engine::Writer(e) => e.insert(text)?,
            Engine::Sheets(e) => {
                let existing = self.input.read(cx).text().to_owned();
                e.set_cell(&self.cell, &format!("{existing}{text}"))?;
            }
            Engine::Slides(e) => {
                let id = self.shape.ok_or("Select a slide text object first")?;
                e.command("text.edit", json!({"id":id,"end":true}))?;
                e.command("text.insert", json!({"text":text}))?;
            }
        }
        self.refresh_input(cx);
        self.render_document(cx);
        cx.notify();
        Ok(())
    }
    pub fn inspect(&self) -> Value {
        match &self.engine {
            Engine::Writer(e) => {
                json!({"workspace":"writer","dirty":self.dirty(),"paragraph":self.paragraph,"pages":self.pages,"revision":e.session.rev(),"selection":e.session.sel,"rulerTabs":self.writer_pages.tab_inspection(),"pageBounds":{"x":f32::from(self.writer_bounds.get().left()),"y":f32::from(self.writer_bounds.get().top()),"width":f32::from(self.writer_bounds.get().size.width),"height":f32::from(self.writer_bounds.get().size.height)}})
            }
            Engine::Sheets(e) => {
                json!({"workspace":"sheets","dirty":self.dirty(),"cell":self.cell,"grid":self.sheet_geometry_inspect(),"sheets":e.session.active().map(|d|d.wb.sheets.iter().map(|s|s.name.clone()).collect::<Vec<_>>())})
            }
            Engine::Slides(e) => {
                json!({"workspace":"slides","dirty":self.dirty(),"view":self.slides_view_inspect(),"target":e.session.active().map(|d|d.selection.target),"shape":self.shape,"slide":e.session.active().map(|d|d.selection.slide),"slides":e.session.active().map(|d|d.doc.slides.len())})
            }
        }
    }
    pub fn commands(&self) -> Vec<Value> {
        let value = match &self.engine {
            Engine::Writer(e) => e.session.registry.describe(),
            Engine::Sheets(e) => serde_json::to_value(e.session.commands()).unwrap_or(Value::Null),
            Engine::Slides(e) => serde_json::to_value(e.session.commands()).unwrap_or(Value::Null),
        };
        value.as_array().cloned().unwrap_or_default()
    }
    pub fn execute(
        &mut self,
        id: &str,
        params: Value,
        cx: &mut Context<Self>,
    ) -> Result<Value, String> {
        if self.kind == EditorKind::Writer && id == "file.autosave" {
            let on = params
                .get("value")
                .and_then(Value::as_bool)
                .unwrap_or(!self.writer_autosaves());
            if on && !self.writer_autosave_eligible() {
                return Err(
                    "Save this document in this session before turning on AutoSave.".into(),
                );
            }
            if let Engine::Writer(e) = &mut self.engine {
                e.session.autosave = on;
            }
            cx.notify();
            return Ok(json!({"value":on}));
        }
        let result = match &mut self.engine {
            Engine::Writer(e) => e.command(id, params),
            Engine::Sheets(e) => e.command(id, params),
            Engine::Slides(e) => e.command(id, params),
        };
        if self.kind == EditorKind::Slides
            && matches!(
                id,
                "media.play" | "media.pause" | "media.toggle" | "media.stop" | "media.seek"
            )
        {
            self.sync_slides_media(cx);
            cx.notify();
            return result;
        }
        if id == "edit.goto" || id == "caret.pageUp" || id == "caret.pageDown" {
            if let Engine::Writer(e) = &self.engine {
                self.page = e.session.page_hint;
            }
        }
        if self.kind == EditorKind::Slides {
            self.sync_slides_media(cx);
        }
        if self.kind == EditorKind::Sheets {
            self.sync_sheet_selection(cx);
        }
        self.refresh_input(cx);
        self.render_document(cx);
        cx.notify();
        result
    }
    fn command(&mut self, id: &str, params: Value, cx: &mut Context<Self>) {
        self.status = self.execute(id, params, cx).err().unwrap_or_default();
    }
    fn apply(&mut self, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_owned();
        match self.kind {
            EditorKind::Sheets => {
                self.command("cell.set", json!({"cell": self.cell, "input": text}), cx)
            }
            EditorKind::Slides => {
                if let Some(id) = self.shape {
                    self.command("text.set", json!({"id":id,"text":text}), cx);
                } else {
                    self.command("slide.new", json!({"title":text}), cx);
                }
            }
            EditorKind::Writer => {
                self.command("text.newParagraph", json!({}), cx);
                if let Engine::Writer(e) = &self.engine {
                    self.paragraph =
                        e.session.sel.focus.path.0.first().copied().unwrap_or(0) as usize;
                }
                self.refresh_input(cx);
            }
        }
    }
    fn render_document(&mut self, cx: &mut Context<Self>) {
        if self.rendering {
            self.render_again = true;
            return;
        }
        enum Snapshot {
            Writer(
                wordcraft_engine::doc::Document,
                usize,
                wordcraft_engine::ViewState,
                wordcraft_engine::doc::Pos,
            ),
            Slides(
                Arc<deckcraft_engine::model::Presentation>,
                usize,
                deckcraft_engine::Target,
                bool,
                Vec<(deckcraft_engine::model::ShapeId, f64)>,
            ),
        }
        let snapshot = match &self.engine {
            Engine::Writer(e) => Snapshot::Writer(
                e.session.doc.clone(),
                self.page,
                e.session.view.clone(),
                e.session.sel.focus.clone(),
            ),
            Engine::Slides(e) => {
                let Ok(d) = e.session.doc() else {
                    return;
                };
                Snapshot::Slides(
                    d.doc.clone(),
                    d.selection.slide,
                    d.selection.target,
                    self.slides_ui.view.grayscale,
                    self.slides_ui.gif.times.clone(),
                )
            }
            Engine::Sheets(_) => return,
        };
        self.rendering = true;
        let task = cx.background_executor().spawn(async move {
            let (png, pages, layout, rendered_page) = match snapshot {
                Snapshot::Writer(doc, page, view, focus) => {
                    let mut session = wordcraft_engine::Session::new(doc);
                    session.view = view;
                    let layout = session.layout();
                    let count = layout.pages.len();
                    let page = layout
                        .caret_on(&focus, page)
                        .map(|caret| caret.page)
                        .unwrap_or(page)
                        .min(count.saturating_sub(1));
                    let Some(p) = layout.pages.get(page) else {
                        return Err("No document pages".to_owned());
                    };
                    let scale = (1800.0 / p.w.max(p.h)).min(1.5).max(0.05);
                    let options =
                        writer_display::options(&session.doc, &layout, &focus, page, &session.view);
                    (
                        wordcraft_engine::render::render_page(&session.doc, p, scale, &options)
                            .to_png(),
                        count,
                        Some(layout),
                        page,
                    )
                }
                Snapshot::Slides(doc, page, target, grayscale, gif_times) => {
                    let png = slides_canvas::render_slides_view_snapshot(
                        &doc, page, target, grayscale, &gif_times,
                    );
                    (png, doc.slides.len(), None, page)
                }
            };
            let mut pixels = image::load_from_memory(&png)
                .map_err(|e| e.to_string())?
                .into_rgba8();
            for pixel in pixels.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Ok((
                Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
                pages,
                layout,
                rendered_page,
            ))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.rendering = false;
                if !this.render_again {
                    match result {
                        Ok((image, pages, layout, rendered_page)) => {
                            this.page = rendered_page;
                            if let Engine::Writer(e) = &mut this.engine {
                                e.session.page_hint = rendered_page;
                                this.writer_pages.reset(rendered_page, image.clone());
                            }
                            this.writer_layout = layout;
                            this.preview = Some(image);
                            this.pages = pages;
                        }
                        Err(error) => this.status = error,
                    }
                }
                if std::mem::take(&mut this.render_again) {
                    this.render_document(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        let path = self.document_path().filter(|path| {
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            match &self.engine {
                Engine::Writer(_) => {
                    matches!(ext.as_str(), "json" | "odt" | "rtf")
                        || wordcraft_engine::io::is_word_package(&ext)
                }
                Engine::Sheets(e) => {
                    matches!(ext.as_str(), "xlsx" | "json")
                        && (e.warnings.is_empty()
                            || e.session.doc().is_ok_and(|d| d.path.is_some()))
                }
                Engine::Slides(_) => matches!(ext.as_str(), "pptx" | "deckcraft"),
            }
        });
        self.save_to(path, None, cx);
    }
    fn save_as(&mut self, cx: &mut Context<Self>) {
        self.save_to(None, None, cx);
    }
    fn save_to(
        &mut self,
        current_path: Option<PathBuf>,
        suggested_name: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        // A continuation belongs only to this save attempt. Early validation failure,
        // picker cancellation and failed writes drop it rather than resuming later.
        let after_save = self.writer_after_save.take();
        self.writer_equation_unmark(cx);
        if self.writer_math_mark.is_some() {
            return;
        }
        if !self.flush_slides_view(cx) || !self.flush_slides_notes(cx) {
            return;
        }
        if self.saving {
            return;
        }
        if self.draft {
            if self.kind == EditorKind::Sheets {
                if !self.sheet_commit_draft(cx) {
                    return;
                }
            } else {
                self.apply(cx);
            }
            if !self.status.is_empty() {
                return;
            }
        }
        let suggested = suggested_name.unwrap_or(match self.kind {
            EditorKind::Writer => "Document.docx",
            EditorKind::Sheets => "Workbook.xlsx",
            EditorKind::Slides => "Presentation.deckcraft",
        });
        let picker = current_path
            .is_none()
            .then(|| cx.prompt_for_new_path(Path::new("."), Some(suggested)));
        let replace = current_path.is_some();
        self.saving = true;
        cx.spawn(async move |this, cx| {
            let selected = if let Some(path) = current_path {
                Some(path)
            } else if let Some(picker) = picker {
                picker.await.ok().and_then(Result::ok).flatten()
            } else {
                None
            };
            let path = match selected {
                Some(path) => path,
                None => {
                    let _ = this.update(cx, |v, cx| {
                        v.saving = false;
                        cx.notify();
                    });
                    return;
                }
            };
            enum Snapshot {
                Writer(
                    wordcraft_engine::doc::Document,
                    u64,
                    Option<wordcraft_engine::io::Password>,
                ),
                Sheets(Arc<gridcraft_engine::model::Workbook>, u64),
                Slides(Arc<deckcraft_engine::model::Presentation>, u64),
            }
            let snapshot = this.update(cx, |v, _| match &mut v.engine {
                Engine::Writer(e) => {
                    e.session.stamp_save();
                    Ok(Snapshot::Writer(
                        e.session.doc.clone(),
                        e.session.rev(),
                        e.session.password.clone(),
                    ))
                }
                Engine::Sheets(e) => e
                    .session
                    .doc()
                    .map(|d| Snapshot::Sheets(d.wb.clone(), d.revision))
                    .map_err(|e| e.to_string()),
                Engine::Slides(e) => e
                    .session
                    .doc()
                    .map(|d| Snapshot::Slides(d.doc.clone(), d.revision))
                    .map_err(|e| e.to_string()),
            });
            let snapshot = match snapshot {
                Ok(Ok(s)) => s,
                _ => {
                    let _ = this.update(cx, |v, cx| {
                        v.saving = false;
                        v.status = "Could not prepare document for saving".into();
                        cx.notify();
                    });
                    return;
                }
            };
            let target = path.clone();
            let task = cx.background_executor().spawn(async move {
                let stamp = if replace {
                    Some(super::SaveStamp::read(&target)?)
                } else {
                    None
                };
                let name = target.to_string_lossy();
                let ext = target
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let (bytes, revision, full) = match snapshot {
                    Snapshot::Writer(doc, rev, password) => (
                        wordcraft_engine::io::save_bytes_with(
                            &name,
                            &doc,
                            password
                                .as_ref()
                                .map(wordcraft_engine::io::Password::as_str),
                        )?,
                        rev,
                        matches!(ext.as_str(), "json" | "odt" | "rtf")
                            || wordcraft_engine::io::is_word_package(&ext),
                    ),
                    Snapshot::Sheets(doc, rev) => (
                        gridcraft_engine::io::save_bytes(&doc, &name).map_err(|e| e.to_string())?,
                        rev,
                        matches!(ext.as_str(), "xlsx" | "json"),
                    ),
                    Snapshot::Slides(doc, rev) => {
                        if !matches!(
                            ext.as_str(),
                            "pptx" | "potx" | "ppsx" | "deckcraft" | "pdf" | "txt" | "md"
                        ) {
                            return Err("Unsupported presentation output format".to_owned());
                        }
                        let fmt = deckcraft_engine::cmd::file::format_for_path(&name);
                        (
                            deckcraft_engine::cmd::file::save_bytes(&doc, fmt)
                                .map_err(|e| e.to_string())?,
                            rev,
                            matches!(fmt, "pptx" | "deckcraft"),
                        )
                    }
                };
                if let Some(stamp) = stamp {
                    super::replace_document(&target, &bytes, &stamp)?;
                } else {
                    super::write_copy(&target, &bytes)?;
                }
                Ok((revision, full))
            });
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.saving = false;
                match result {
                    Ok((revision, full)) => {
                        if full {
                            match &mut v.engine {
                                Engine::Writer(e) => {
                                    e.session.path = Some(path.clone());
                                    v.writer_autosave_path = Some(path.clone());
                                    if e.session.rev() == revision {
                                        e.session.dirty = false;
                                    }
                                }
                                Engine::Sheets(e) => {
                                    if let Ok(d) = e.session.doc_mut() {
                                        d.path = Some(path.to_string_lossy().into_owned());
                                        if d.revision == revision {
                                            d.saved = d.wb.clone();
                                        }
                                    }
                                }
                                Engine::Slides(e) => {
                                    if let Ok(d) = e.session.doc_mut() {
                                        d.path = Some(path.to_string_lossy().into_owned());
                                        if d.revision == revision {
                                            d.saved_doc = d.doc.clone();
                                        }
                                    }
                                }
                            }
                        }
                        v.status = format!("Saved {}", path.display());
                        if let Some(pending) = after_save {
                            v.writer_finish_after_save(pending, Ok((revision, full)), cx);
                        }
                    }
                    Err(error) => {
                        v.writer_autosave_path = None;
                        if let Some(pending) = after_save {
                            v.writer_finish_after_save(pending, Err(error), cx);
                        } else {
                            v.status = error;
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn writer_autosave_eligible(&self) -> bool {
        let Engine::Writer(e) = &self.engine else {
            return false;
        };
        let Some(path) = &e.session.path else {
            return false;
        };
        let ext = path
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        self.writer_autosave_path.as_ref() == Some(path)
            && (matches!(ext.as_str(), "json" | "odt" | "rtf")
                || wordcraft_engine::io::is_word_package(&ext))
    }
    fn writer_autosaves(&self) -> bool {
        self.writer_autosave_eligible()
            && matches!(&self.engine, Engine::Writer(e) if e.session.autosave)
    }
    fn writer_autosave_tick(&mut self, cx: &mut Context<Self>) {
        let Engine::Writer(e) = &self.engine else {
            return;
        };
        if e.session.rev() != self.writer_observed_revision {
            self.writer_observed_revision = e.session.rev();
            self.writer_last_edit = std::time::Instant::now();
            return;
        }
        if self.writer_autosaves()
            && e.dirty()
            && !self.saving
            && self.writer_last_edit.elapsed() >= std::time::Duration::from_millis(2500)
        {
            self.save(cx);
        }
    }
}
impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.kind {
            EditorKind::Writer => self.render_writer(window, cx),
            EditorKind::Sheets => self.render_sheets(window, cx),
            EditorKind::Slides => self.render_slides(window, cx),
        }
    }
}
