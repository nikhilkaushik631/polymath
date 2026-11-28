//! Native Reader canvas backed by one retained PDF engine session.
pub use crate::pdf::comment_preferences::CommentPreferences;
use crate::{
    components::{self as ui, ButtonVariant},
    editors::input::{Changed as InputChanged, Submitted, TextInput},
    pdf::{PdfDocument, PdfExport, SearchMatch},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{
    ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, MouseButton,
    ObjectFit, Render, RenderImage, SharedString, Window, actions, canvas, div, fill, point,
    prelude::*, px, size,
};
use pdfcraft_engine::Edit;
#[derive(Clone)]
pub struct CommentPreferencesChanged(pub CommentPreferences);
#[path = "pdf_tools.rs"]
mod advanced_tools;
#[path = "pdf_combine_view.rs"]
mod combine_view;
pub use combine_view::CombineView;
#[path = "pdf_comments_view.rs"]
mod comments_view;
#[path = "pdf_forms_view.rs"]
mod forms_view;
#[path = "pdf_optimize_view.rs"]
mod optimize_view;
#[path = "pdf_print_view.rs"]
mod print_view;
use pdfcraft_render::{DocInfo, OutlineItem, PageText};
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

actions!(
    pdf_view,
    [
        PreviousPage,
        NextPage,
        ZoomIn,
        ZoomOut,
        FitPage,
        Find,
        CopyPage,
        CopySelection,
        Undo,
        Redo,
        SaveCopy,
        DrawCancel,
        DrawCycleFocus,
        Print
    ]
);
pub struct Changed;
pub struct CombineRequested;
/// A newly created, unsaved PDF; the originating source session stays intact.
pub struct Created {
    pub name: String,
    pub document: Arc<Mutex<PdfDocument>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PdfLayout {
    #[default]
    Single,
    Continuous,
    Facing,
    ContinuousFacing,
}
impl PdfLayout {
    fn facing(self) -> bool {
        matches!(self, Self::Facing | Self::ContinuousFacing)
    }
    fn continuous(self) -> bool {
        matches!(self, Self::Continuous | Self::ContinuousFacing)
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PdfReadingPosition {
    pub page: usize,
    pub zoom: f32,
    pub fit: bool,
    pub fit_width: bool,
    pub rotation: u16,
    pub layout: PdfLayout,
    pub offset: [f32; 2],
}

struct CachedPage {
    page: usize,
    scale: u32,
    generation: u64,
    rotation: u16,
    image: Arc<RenderImage>,
    text: Arc<PageText>,
}
struct Snapshot {
    info: DocInfo,
    comments_hidden: bool,
    dirty: bool,
    undo: bool,
    redo: bool,
    generation: u64,
    fields: Arc<Vec<pdfcraft_engine::FormField>>,
    signatures: Arc<Vec<pdfcraft_engine::SignatureInfo>>,
}
impl Snapshot {
    fn read(document: &PdfDocument) -> Self {
        Self {
            info: document.info().clone(),
            comments_hidden: document.comments_hidden(),
            dirty: document.dirty(),
            undo: document.can_undo(),
            redo: document.can_redo(),
            generation: document.generation(),
            fields: document.form_fields(),
            signatures: document.signatures(),
        }
    }
}

pub struct PdfView {
    comments: comments_view::Comments,
    form_editor: forms_view::FormEditor,
    single_width: Rc<std::cell::Cell<f32>>,
    raw_canvas_bounds: Rc<RefCell<Option<gpui::Bounds<gpui::Pixels>>>>,
    optimizer: Option<optimize_view::Optimizer>,
    print_dialog: Option<print_view::PrintDialog>,
    advanced_dialog: Option<advanced_tools::AdvancedDialog>,
    advanced_focus: bool,
    session: Arc<Mutex<PdfDocument>>,
    focus: FocusHandle,
    dark: bool,
    info: DocInfo,
    page: usize,
    zoom: f32,
    fit: bool,
    layout: PdfLayout,
    layout_menu: bool,
    multi_scroll: gpui::UniformListScrollHandle,
    visible_pages: std::ops::Range<usize>,
    last_multi_y: f32,
    outline: bool,
    tools: bool,
    tools_mode: bool,
    other_panel: Option<&'static str>,
    thumbnail_start: usize,
    thumbnails: Vec<(usize, Arc<RenderImage>)>,
    thumbnail_busy: bool,
    thumbnail_error: Option<String>,
    thumbnail_cancel: Arc<AtomicBool>,
    page_input: Entity<TextInput>,
    fit_width: bool,
    view_rotation: u16,
    viewport_zoom: Rc<std::cell::Cell<f32>>,
    scroll: gpui::ScrollHandle,
    hand: bool,
    pan_start: Option<(gpui::Point<gpui::Pixels>, gpui::Point<gpui::Pixels>)>,
    ink: bool,
    stroke: Vec<[f32; 2]>,
    tool_group: String,
    tool_search_visible: bool,
    tool_search: Entity<TextInput>,
    tool_prompt: Option<String>,
    tool_input: Entity<TextInput>,
    forms: bool,
    fields: Arc<Vec<pdfcraft_engine::FormField>>,
    signatures: Arc<Vec<pdfcraft_engine::SignatureInfo>>,
    selected_field: Option<String>,
    field_input: Entity<TextInput>,
    field_dirty: bool,
    field_pending: bool,
    editable: bool,
    dirty: bool,
    undo: bool,
    redo: bool,
    generation: u64,
    busy: bool,
    mutation: bool,
    pending: bool,
    cache: VecDeque<CachedPage>,
    render_errors: std::collections::HashMap<usize, String>,
    notice: Option<String>,
    search_visible: bool,
    search: Entity<TextInput>,
    matches: Vec<SearchMatch>,
    match_index: usize,
    search_cancel: Arc<AtomicBool>,
    canvas_bounds: Rc<RefCell<Option<gpui::Bounds<gpui::Pixels>>>>,
    selection: Option<(usize, usize)>,
    selecting: bool,
}
impl EventEmitter<Changed> for PdfView {}
impl EventEmitter<CommentPreferencesChanged> for PdfView {}
impl EventEmitter<Created> for PdfView {}
impl EventEmitter<CombineRequested> for PdfView {}
impl Drop for PdfView {
    fn drop(&mut self) {
        if let Some(optimizer) = &self.optimizer {
            optimizer.cancel();
        }
        self.search_cancel.store(true, Ordering::Relaxed);
        self.thumbnail_cancel.store(true, Ordering::Relaxed);
    }
}
impl PdfView {
    pub fn new(session: Arc<Mutex<PdfDocument>>, dark: bool, cx: &mut Context<Self>) -> Self {
        cx.bind_keys([
            KeyBinding::new("escape", DrawCancel, Some("PdfDrawing")),
            KeyBinding::new("escape", DrawCancel, Some("PdfDrawPopup")),
            KeyBinding::new("escape", DrawCancel, Some("PdfDrawPopup > PolymathTextInput")),
            KeyBinding::new("tab", DrawCycleFocus, Some("PdfDrawPopup")),
            KeyBinding::new("shift-tab", DrawCycleFocus, Some("PdfDrawPopup")),
            KeyBinding::new("tab", DrawCycleFocus, Some("PdfDrawPopup > PolymathTextInput")),
            KeyBinding::new("shift-tab", DrawCycleFocus, Some("PdfDrawPopup > PolymathTextInput")),
            KeyBinding::new("cmd-p", Print, Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary")),
            KeyBinding::new(
                "pageup",
                PreviousPage,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "pagedown",
                NextPage,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-+",
                ZoomIn,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd--",
                ZoomOut,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-0",
                FitPage,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-f",
                Find,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-shift-c",
                CopyPage,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-c",
                CopySelection,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-z",
                Undo,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-shift-z",
                Redo,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
            KeyBinding::new(
                "cmd-shift-s",
                SaveCopy,
                Some("PdfView && !PolymathTextInput && !PdfOptimizer && !PdfFieldProperties && !PdfPrint && !PdfCommentProperties && !PdfCommentSummary"),
            ),
        ]);
        let search = cx.new(|cx| TextInput::new("", dark, cx));
        cx.subscribe(&search, |this, _, _: &Submitted, cx| this.start_search(cx))
            .detach();
        let page_input = cx.new(|cx| TextInput::new("1", dark, cx));
        cx.subscribe(&page_input, |this, _, _: &Submitted, cx| {
            let value = this.page_input.read(cx).text().trim().to_owned();
            let page = value
                .parse::<usize>()
                .ok()
                .and_then(|p| p.checked_sub(1))
                .or_else(|| this.info.pages.iter().position(|p| p.label == value));
            if let Some(page) = page {
                this.go_to(page, cx);
            }
        })
        .detach();
        let tool_input = cx.new(|cx| TextInput::new("", dark, cx));
        let tool_search = cx.new(|cx| TextInput::new("", dark, cx));
        cx.subscribe(&tool_search, |_, _, _: &InputChanged, cx| cx.notify())
            .detach();
        cx.subscribe(&tool_input, |this, _, _: &Submitted, cx| {
            this.apply_tool_text(cx)
        })
        .detach();
        let field_input = cx.new(|cx| TextInput::new("", dark, cx));
        cx.subscribe(&field_input, |this, _, _: &Submitted, cx| {
            this.apply_field(cx)
        })
        .detach();
        cx.subscribe(&field_input, |this, _, _: &InputChanged, cx| {
            this.field_dirty = true;
            cx.emit(Changed);
            cx.notify();
        })
        .detach();
        let comments = comments_view::Comments::new(dark, cx);
        let mut this = Self {
            comments,
            form_editor: Default::default(),
            single_width: Rc::new(std::cell::Cell::new(0.0)),
            raw_canvas_bounds: Rc::new(RefCell::new(None)),
            optimizer: None,
            print_dialog: None,
            advanced_dialog: None,
            advanced_focus: false,
            session,
            focus: cx.focus_handle(),
            dark,
            info: DocInfo::default(),
            page: 0,
            zoom: 1.0,
            fit: true,
            layout: PdfLayout::Single,
            layout_menu: false,
            multi_scroll: gpui::UniformListScrollHandle::new(),
            visible_pages: 0..0,
            last_multi_y: 0.0,
            outline: false,
            tools: false,
            tools_mode: false,
            other_panel: None,
            thumbnail_start: 0,
            thumbnails: Vec::new(),
            thumbnail_busy: false,
            thumbnail_error: None,
            thumbnail_cancel: Arc::new(AtomicBool::new(false)),
            page_input,
            fit_width: true,
            view_rotation: 0,
            viewport_zoom: Rc::new(std::cell::Cell::new(1.0)),
            scroll: gpui::ScrollHandle::new(),
            hand: false,
            pan_start: None,
            ink: false,
            stroke: Vec::new(),
            tool_group: "organize".into(),
            tool_search_visible: false,
            tool_search,
            tool_prompt: None,
            tool_input,
            forms: false,
            fields: Arc::new(Vec::new()),
            signatures: Arc::new(Vec::new()),
            selected_field: None,
            field_input,
            field_dirty: false,
            field_pending: false,
            editable: true,
            dirty: false,
            undo: false,
            redo: false,
            generation: 0,
            busy: false,
            mutation: false,
            pending: false,
            cache: VecDeque::new(),
            render_errors: std::collections::HashMap::new(),
            notice: None,
            search_visible: false,
            search,
            matches: Vec::new(),
            match_index: 0,
            search_cancel: Arc::new(AtomicBool::new(false)),
            canvas_bounds: Rc::new(RefCell::new(None)),
            selection: None,
            selecting: false,
        };
        this.load_page(cx);
        this
    }
    /// Apply shared preferences without re-emitting a change (host broadcasts safely).
    pub fn set_comment_preferences(
        &mut self,
        preferences: CommentPreferences,
        cx: &mut Context<Self>,
    ) {
        self.comments.preferences = preferences.normalized();
        self.sync_draw_number(cx);
        cx.notify();
    }
    pub fn comment_preferences(&self) -> CommentPreferences {
        self.comments.preferences.clone()
    }
    /// The host calls this after making a loaded or generated PDF tab visible.
    pub fn focus(&mut self, window: &mut Window, _cx: &mut Context<Self>) {
        window.focus(&self.focus);
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            self.form_editor.set_dark(dark, cx);
            self.comments.set_dark(dark, cx);
            if let Some(dialog) = &mut self.print_dialog {
                dialog.set_dark(dark, cx);
            }
            if let Some(optimizer) = &mut self.optimizer {
                optimizer.set_dark(dark, cx);
            }
            if let Some(dialog) = &mut self.advanced_dialog {
                dialog.set_dark(dark, cx);
            }
            self.search.update(cx, |input, cx| input.set_dark(dark, cx));
            self.page_input
                .update(cx, |input, cx| input.set_dark(dark, cx));
            self.tool_input
                .update(cx, |input, cx| input.set_dark(dark, cx));
            self.tool_search
                .update(cx, |input, cx| input.set_dark(dark, cx));
            self.field_input
                .update(cx, |input, cx| input.set_dark(dark, cx));
            cx.notify();
        }
    }
    pub fn set_tools_mode(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.tools_mode != enabled {
            self.tools_mode = enabled;
            self.tools = enabled;
            self.tool_group.clear();
            cx.notify();
        }
    }
    pub fn select_tool_group(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if !pdfcraft_engine::catalog::TOOL_GROUPS
            .iter()
            .any(|group| group.id == id)
        {
            return false;
        }
        self.tools = true;
        self.tool_group = id.into();
        self.tool_prompt = None;
        cx.notify();
        true
    }
    /// Read-only layout evidence for the opt-in authenticated control bridge.
    pub fn inspect_geometry(&self) -> serde_json::Value {
        let bounds = |value: Option<gpui::Bounds<gpui::Pixels>>| {
            value.map(|b| {
                [
                    f32::from(b.origin.x),
                    f32::from(b.origin.y),
                    f32::from(b.size.width),
                    f32::from(b.size.height),
                ]
            })
        };
        let current = self.current().map(|cached| {
            let size = cached.image.size(0);
            serde_json::json!({"page":cached.page,"scale":cached.scale,
                "generation":cached.generation,"image":[size.width,size.height]})
        });
        serde_json::json!({
            "page":self.page,"pages":self.info.pages.len(),"current":current,
            "cache_pages":self.cache.iter().map(|p|p.page).collect::<Vec<_>>(),
            "raw_canvas_bounds":bounds(*self.raw_canvas_bounds.borrow()),
            "canvas_bounds":bounds(*self.canvas_bounds.borrow()),
            "single_width":self.single_width.get(),"fit":self.fit,
            "fit_width":self.fit_width,"layout":self.layout,"zoom":self.zoom,
            "viewport_zoom":self.viewport_zoom.get(),"notice_visible":self.notice.is_some(),
            "forms":self.forms,"outline":self.outline,"other_panel":self.other_panel,
            "print_dialog":self.print_dialog.is_some(),"optimizer":self.optimizer.is_some(),"advanced_dialog":self.advanced_dialog.is_some(),
            "form_properties":self.form_editor.has_properties(),
            "comment_properties":self.comments.has_properties(),"comment_draft":self.comments.dirty(),
            "comments_hidden":self.comments.hidden(),"comment_summary":self.comments.has_summary(),
            "comment_selection":self.comments.inspect_selection(),
            "busy":self.busy,"generation":self.generation
        })
    }
    pub fn reading_position(&self) -> PdfReadingPosition {
        let offset = if self.layout.continuous() {
            self.multi_scroll.0.borrow().base_handle.offset()
        } else {
            self.scroll.offset()
        };
        PdfReadingPosition {
            page: self.page,
            zoom: self.zoom,
            fit: self.fit,
            fit_width: self.fit_width,
            rotation: self.view_rotation,
            layout: self.layout,
            offset: [f32::from(offset.x), f32::from(offset.y)],
        }
    }
    pub fn restore_position(&mut self, position: PdfReadingPosition, cx: &mut Context<Self>) {
        self.page = position.page.min(100_000);
        self.zoom = if position.zoom.is_finite() {
            position.zoom.clamp(0.25, 4.0)
        } else {
            1.0
        };
        self.fit = position.fit;
        self.fit_width = position.fit_width;
        self.view_rotation = (position.rotation / 90 % 4) * 90;
        self.layout = position.layout;
        let offset = position.offset.map(|value| {
            if value.is_finite() {
                value.clamp(-10_000_000.0, 0.0)
            } else {
                0.0
            }
        });
        self.scroll.set_offset(point(px(offset[0]), px(offset[1])));
        self.multi_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(offset[0]), px(offset[1])));
        self.page_input.update(cx, |input, cx| {
            input.set_text(&(self.page + 1).to_string(), cx)
        });
        self.load_page(cx);
        cx.notify();
    }
    pub fn set_editable(&mut self, editable: bool, cx: &mut Context<Self>) {
        self.editable = editable;
        cx.notify();
    }
    pub fn dirty(&self) -> bool {
        self.dirty
            || self.mutation
            || self.field_dirty
            || self.form_editor.dirty()
            || self.comments.dirty()
    }
    pub fn narration_source(&self) -> Option<(pdfcraft_engine::export::ExportSource, usize)> {
        self.session
            .try_lock()
            .ok()?
            .narration_source()
            .map(|source| (source, self.page))
    }
    pub fn readable_text(&self) -> String {
        let Some(page) = self.current() else {
            return String::new();
        };
        match self.selection_range() {
            Some(range) => page.text.text_of(range),
            None => page.text.plain_text(),
        }
    }
    pub fn busy(&self) -> bool {
        self.busy
    }
    fn render_scale(&self) -> f32 {
        if self.fit { 2.0 } else { self.zoom * 2.0 }
    }
    fn current(&self) -> Option<&CachedPage> {
        self.cached(self.page)
    }
    fn cached(&self, page: usize) -> Option<&CachedPage> {
        self.cache.iter().find(|p| {
            p.page == page
                && p.scale == self.render_scale().to_bits()
                && p.generation == self.generation
                && p.rotation == self.view_rotation
        })
    }
    fn apply_snapshot(&mut self, snapshot: Snapshot) {
        if self.generation != snapshot.generation {
            self.cache.clear();
            self.render_errors.clear();
            self.thumbnails.clear();
            self.thumbnail_error = None;
            self.matches.clear();
            self.selection = None;
        }
        self.comments
            .reconcile_selection(&self.info, &snapshot.info);
        self.comments.set_hidden(snapshot.comments_hidden);
        self.info = snapshot.info;
        self.fields = snapshot.fields;
        self.signatures = snapshot.signatures;
        self.dirty = snapshot.dirty;
        self.undo = snapshot.undo;
        self.redo = snapshot.redo;
        self.generation = snapshot.generation;
        self.page = self.page.min(self.info.pages.len().saturating_sub(1));
    }
    fn load_thumbnails(&mut self, cx: &mut Context<Self>) {
        self.thumbnail_cancel.store(true, Ordering::Relaxed);
        self.thumbnail_cancel = Arc::new(AtomicBool::new(false));
        self.thumbnails.clear();
        self.thumbnail_error = None;
        self.thumbnail_busy = true;
        let cancel = self.thumbnail_cancel.clone();
        let session = self.session.clone();
        let start = self
            .thumbnail_start
            .min(self.info.pages.len().saturating_sub(1));
        let end = (start + 8).min(self.info.pages.len());
        self.thumbnail_start = start;
        let task = cx.background_executor().spawn(async move {
            let mut thumbnails = Vec::new();
            let mut generation = 0;
            for page in start..end {
                if cancel.load(Ordering::Relaxed) {
                    return Ok((generation, thumbnails));
                }
                let mut document = session
                    .lock()
                    .map_err(|_| "The PDF session could not be accessed".to_owned())?;
                let current_generation = document.generation();
                if !thumbnails.is_empty() && generation != current_generation {
                    return Ok((current_generation, Vec::new()));
                }
                generation = current_generation;
                let mut pixels = document.thumbnail(page)?;
                for pixel in pixels.pixels_mut() {
                    pixel.0.swap(0, 2);
                }
                thumbnails.push((
                    page,
                    Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
                ));
            }
            Ok::<_, String>((generation, thumbnails))
        });
        let cancel = self.thumbnail_cancel.clone();
        cx.spawn(async move |this, cx| {
            let result = task.await;
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                this.thumbnail_busy = false;
                match result {
                    Ok((generation, thumbnails)) if generation == this.generation => {
                        this.thumbnails = thumbnails
                    }
                    Ok(_) => {}
                    Err(error) => this.thumbnail_error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn load_page(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            self.pending = true;
            return;
        }
        if self.current().is_some() {
            self.load_visible(cx);
            cx.notify();
            return;
        }
        self.start_render(self.page, cx);
    }
    fn load_visible(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.layout == PdfLayout::Single {
            return;
        }
        if let Some(page) = self
            .visible_pages
            .clone()
            .take(6)
            .find(|page| self.cached(*page).is_none() && !self.render_errors.contains_key(page))
        {
            self.start_render(page, cx);
        }
    }
    fn start_render(&mut self, page: usize, cx: &mut Context<Self>) {
        self.busy = true;
        self.pending = false;
        let session = self.session.clone();
        let scale = self.render_scale();
        let rotation = self.view_rotation;
        let task = cx.background_executor().spawn(async move {
            let mut document = session
                .lock()
                .map_err(|_| "The PDF session could not be accessed".to_owned())?;
            let snapshot = Snapshot::read(&document);
            let rendered = document.render_page(page, scale).map(|rendered| {
                let mut bgra = match rotation {
                    90 => image::imageops::rotate90(rendered.pixels.as_ref()),
                    180 => image::imageops::rotate180(rendered.pixels.as_ref()),
                    270 => image::imageops::rotate270(rendered.pixels.as_ref()),
                    _ => rendered.pixels.as_ref().clone(),
                };
                for pixel in bgra.pixels_mut() {
                    pixel.0.swap(0, 2);
                }
                (
                    CachedPage {
                        page,
                        scale: scale.to_bits(),
                        generation: rendered.generation,
                        rotation,
                        image: Arc::new(RenderImage::new(vec![image::Frame::new(bgra)])),
                        text: rendered.text,
                    },
                    rendered.warnings,
                )
            });
            Ok::<_, String>((snapshot, rendered))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok((snapshot, rendered)) => {
                        this.apply_snapshot(snapshot);
                        match rendered {
                            Ok((page, warnings)) => {
                                this.cache.retain(|old| {
                                    !(old.page == page.page && old.scale == page.scale)
                                });
                                this.cache.push_front(page);
                                while this.cache.len() > 6 {
                                    this.cache.pop_back();
                                }
                                if !warnings.is_empty() {
                                    this.notice = Some(warnings.join("; "));
                                }
                            }
                            Err(error) => {
                                this.render_errors.insert(page, error.clone());
                                this.notice = Some(error);
                            }
                        }
                    }
                    Err(error) => this.notice = Some(error),
                }
                cx.emit(Changed);
                cx.notify();
                if this.pending {
                    this.pending = false;
                    this.load_page(cx);
                } else {
                    this.load_visible(cx);
                }
            });
        })
        .detach();
        cx.notify();
    }
    fn go_to(&mut self, page: usize, cx: &mut Context<Self>) {
        if page >= self.info.pages.len() {
            return;
        }
        self.comments.cancel_gesture();
        self.search_cancel.store(true, Ordering::Relaxed);
        self.page = page;
        if self.layout.continuous() {
            let row = if self.layout.facing() { page / 2 } else { page };
            self.multi_scroll
                .scroll_to_item_strict(row, gpui::ScrollStrategy::Top);
        }
        self.page_input
            .update(cx, |input, cx| input.set_text(&(page + 1).to_string(), cx));
        self.scroll.set_offset(point(px(0.0), px(0.0)));
        self.selection = None;
        self.selecting = false;
        self.notice = None;
        self.load_page(cx);
        cx.notify();
    }
    fn zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.comments.cancel_gesture();
        if self.fit {
            self.zoom = self.viewport_zoom.get();
        }
        self.fit = false;
        self.fit_width = false;
        self.zoom = (self.zoom * factor).clamp(0.25, 4.0);
        self.load_page(cx);
    }
    fn copy_page(&mut self, cx: &mut Context<Self>) {
        if let Some(page) = self.current() {
            cx.write_to_clipboard(ClipboardItem::new_string(page.text.plain_text()));
            self.notice = Some("Page text copied".into());
            cx.notify();
        }
    }
    fn selection_range(&self) -> Option<std::ops::Range<usize>> {
        self.selection.map(|(a, b)| a.min(b)..a.max(b) + 1)
    }
    fn view_point(&self, position: gpui::Point<gpui::Pixels>) -> Option<[f32; 2]> {
        let bounds = self.canvas_bounds.borrow();
        let bounds = bounds.as_ref()?;
        if !bounds.contains(&position) {
            return None;
        }
        let info = self.info.pages.get(self.page)?;
        let (width, height) = if self.view_rotation % 180 == 0 {
            (info.width, info.height)
        } else {
            (info.height, info.width)
        };
        let x = ((position.x - bounds.origin.x) / bounds.size.width) * width;
        let y = ((position.y - bounds.origin.y) / bounds.size.height) * height;
        Some(match self.view_rotation {
            90 => [y, info.height - x],
            180 => [info.width - x, info.height - y],
            270 => [info.width - y, x],
            _ => [x, y],
        })
    }
    fn glyph_at(&self, position: gpui::Point<gpui::Pixels>) -> Option<usize> {
        let [x, y] = self.view_point(position)?;
        self.current()?.text.nearest(x, y)
    }
    fn activate_link(&mut self, position: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        let target = (|| {
            let [x, y] = self.view_point(position)?;
            let info = self.info.pages.get(self.page)?;
            let [x, y] = info.view_to_user(x, y);
            self.info
                .links
                .iter()
                .find(|link| {
                    link.page == self.page
                        && x >= link.rect[0].min(link.rect[2])
                        && x <= link.rect[0].max(link.rect[2])
                        && y >= link.rect[1].min(link.rect[3])
                        && y <= link.rect[1].max(link.rect[3])
                })
                .map(|link| link.target.clone())
        })();
        match target {
            Some(pdfcraft_render::LinkTarget::Page(page, _)) => self.go_to(page, cx),
            Some(pdfcraft_render::LinkTarget::Uri(uri))
                if ["https://", "http://", "mailto:"]
                    .iter()
                    .any(|prefix| uri.to_ascii_lowercase().starts_with(prefix)) =>
            {
                cx.open_url(&uri)
            }
            Some(_) => {
                self.notice = Some("This PDF link action is not supported here".into());
                cx.notify();
            }
            None => {}
        }
    }
    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        if let (Some(page), Some(range)) = (self.current(), self.selection_range()) {
            cx.write_to_clipboard(ClipboardItem::new_string(page.text.text_of(range)));
            self.notice = Some("Selected text copied".into());
            cx.notify();
        }
    }
    fn highlight_selection(&mut self, cx: &mut Context<Self>) {
        let (Some(page), Some(range), Some(info)) = (
            self.current(),
            self.selection_range(),
            self.info.pages.get(self.page),
        ) else {
            self.notice = Some("Drag across page text to select it first".into());
            cx.notify();
            return;
        };
        let contents = page.text.text_of(range.clone());
        let quads = page
            .text
            .line_rects(range)
            .into_iter()
            .map(|rect| info.view_rect_to_quad(rect))
            .collect();
        let shape = pdfcraft_engine::Shape::TextMarkup {
            kind: pdfcraft_engine::Markup::Highlight,
            quads,
        };
        let style = self.comments.preferences.style_for_shape(&shape);
        self.edit(
            Edit::AddAnnotation(pdfcraft_engine::NewAnnotation {
                page: self.page,
                shape,
                style,
                contents,
                author: self.comments.preferences.author.clone(),
            }),
            cx,
        );
    }
    fn mutate(
        &mut self,
        operation: impl FnOnce(&mut PdfDocument) -> Result<(), String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.comments.has_draft() {
            self.notice =
                Some("Post, apply, or cancel comment drafts before changing the document".into());
            cx.notify();
            return;
        }
        if !self.editable {
            self.notice = Some("Open the original in its editor to make changes".into());
            cx.notify();
            return;
        }
        if self.busy {
            self.notice = Some("Wait for the current PDF operation to finish".into());
            cx.notify();
            return;
        }
        self.busy = true;
        self.mutation = true;
        self.notice = None;
        cx.emit(Changed);
        cx.notify();
        let session = self.session.clone();
        let task = cx.background_executor().spawn(async move {
            let mut document = session
                .lock()
                .map_err(|_| "The PDF session could not be accessed".to_owned())?;
            let result = operation(&mut document);
            Ok::<_, String>((Snapshot::read(&document), result))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                this.mutation = false;
                this.pending = false;
                match result {
                    Ok((snapshot, result)) => {
                        this.apply_snapshot(snapshot);
                        match result {
                            Ok(()) => {
                                if this.field_pending {
                                    this.field_dirty = false;
                                }
                            }
                            Err(error) => this.notice = Some(error),
                        }
                    }
                    Err(error) => this.notice = Some(error),
                }
                this.field_pending = false;
                cx.emit(Changed);
                this.load_page(cx);
                cx.notify();
            });
        })
        .detach();
    }
    fn edit(&mut self, edit: Edit, cx: &mut Context<Self>) {
        self.mutate(move |document| document.apply(edit), cx);
    }
    pub fn save_copy(&mut self, cx: &mut Context<Self>) {
        if self.comments.has_draft() {
            self.notice = Some("Post, apply, or cancel comment drafts before saving".into());
            cx.notify();
            return;
        }
        if self.form_editor.has_properties() {
            self.notice = Some("Apply or cancel field properties before saving".into());
            cx.notify();
            return;
        }
        if self.field_dirty {
            self.notice = Some("Apply or cancel the form value before saving".into());
            cx.notify();
            return;
        }
        if self.busy {
            self.notice = Some("Wait for the current PDF operation to finish".into());
            cx.notify();
            return;
        }
        let directory = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let receiver = cx.prompt_for_new_path(&directory, Some("Document copy.pdf"));
        cx.spawn(async move |this, cx| match receiver.await {
            Ok(Ok(Some(path))) => {
                let _ = this.update(cx, |this, cx| {
                    this.mutate(move |document| document.save_copy(&path), cx)
                });
            }
            Ok(Err(error)) => {
                let _ = this.update(cx, |this, cx| {
                    this.notice = Some(error.to_string());
                    cx.notify();
                });
            }
            _ => {}
        })
        .detach();
    }
    fn start_search(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            self.notice = Some("Wait for the current PDF operation, then search again".into());
            cx.notify();
            return;
        }
        let query = self.search.read(cx).text().trim().to_owned();
        if query.is_empty() {
            self.matches.clear();
            cx.notify();
            return;
        }
        self.search_cancel.store(true, Ordering::Relaxed);
        self.search_cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.search_cancel.clone();
        let session = self.session.clone();
        self.busy = true;
        self.notice = Some("Searching pages…".into());
        let task = cx.background_executor().spawn(async move {
            let mut document = session
                .lock()
                .map_err(|_| "The PDF session could not be accessed".to_owned())?;
            let mut matches = Vec::new();
            for page in 0..document.info().pages.len() {
                if cancel.load(Ordering::Relaxed) {
                    return Ok((matches, true));
                }
                matches.extend(document.search_page(page, &query, false, false)?);
                if matches.len() >= 5_000 {
                    matches.truncate(5_000);
                    break;
                }
            }
            Ok::<_, String>((matches, false))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok((matches, cancelled)) => {
                        this.matches = matches;
                        this.match_index = 0;
                        this.notice = Some(if cancelled {
                            "Search cancelled".into()
                        } else {
                            format!(
                                "{} match{}{}",
                                this.matches.len(),
                                if this.matches.len() == 1 { "" } else { "es" },
                                if this.matches.len() == 5_000 {
                                    " (result limit)"
                                } else {
                                    ""
                                }
                            )
                        });
                        if !cancelled {
                            if let Some(found) = this.matches.first() {
                                this.page = found.page;
                            }
                        }
                    }
                    Err(error) => this.notice = Some(error),
                }
                this.pending = false;
                this.load_page(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn next_match(&mut self, cx: &mut Context<Self>) {
        if self.matches.is_empty() {
            return;
        }
        self.match_index = (self.match_index + 1) % self.matches.len();
        self.go_to(self.matches[self.match_index].page, cx);
    }
    fn select_field(&mut self, name: String, cx: &mut Context<Self>) {
        if self.field_dirty {
            self.notice = Some("Apply or cancel the current form value first".into());
            cx.notify();
            return;
        }
        if let Some(field) = self.fields.iter().find(|field| field.name == name) {
            let value = field.value.join("; ");
            if let Some(page) = field.widgets.iter().find_map(|widget| widget.page) {
                self.page = page;
            }
            self.selected_field = Some(name);
            self.field_input
                .update(cx, |input, cx| input.set_text(&value, cx));
            self.load_page(cx);
            cx.notify();
        }
    }
    fn apply_field(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            self.notice = Some("Wait for the current PDF operation to finish".into());
            cx.notify();
            return;
        }
        let Some(field) = self
            .fields
            .iter()
            .find(|field| Some(&field.name) == self.selected_field.as_ref())
        else {
            return;
        };
        if field.read_only() {
            self.notice = Some("This form field is read-only".into());
            cx.notify();
            return;
        }
        let value = self.field_input.read(cx).text().to_owned();
        let value = match field.kind {
            pdfcraft_engine::FormFieldKind::Text => pdfcraft_engine::FieldValue::Text(value),
            pdfcraft_engine::FormFieldKind::Combo | pdfcraft_engine::FormFieldKind::List => {
                pdfcraft_engine::FieldValue::Choice(vec![value])
            }
            _ => {
                self.notice = Some("Choose one of this field’s controls".into());
                cx.notify();
                return;
            }
        };
        let name = field.name.clone();
        self.field_pending = true;
        self.edit(Edit::SetFieldValue { name, value }, cx);
    }
    fn fields_panel(&self, p: Palette, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let mut panel = ui::column()
            .id("pdf-fields-scroll")
            .w(scaled(230.0))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .p(scaled(12.0))
            .border_l_1()
            .border_color(p.line)
            .child(ui::section_header("Form fields", p));
        for (index, field) in self.fields.iter().enumerate().take(2_000) {
            let name = field.name.clone();
            let selected = self.selected_field.as_ref() == Some(&name);
            panel = panel.child(
                ui::button(
                    ("pdf-form-field", index),
                    field.tooltip.clone().unwrap_or_else(|| name.clone()),
                    p,
                    if selected {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .justify_start()
                .overflow_hidden()
                .on_click(cx.listener(move |this, _, _, cx| this.select_field(name.clone(), cx))),
            );
            if !selected {
                continue;
            }
            if field.read_only() {
                panel = panel.child(ui::caption("Read-only", p));
                continue;
            }
            match field.kind {
                pdfcraft_engine::FormFieldKind::Text
                | pdfcraft_engine::FormFieldKind::Combo
                | pdfcraft_engine::FormFieldKind::List => {
                    panel = panel.child(self.field_input.clone()).child(
                        ui::row()
                            .flex_wrap()
                            .child(
                                ui::button(
                                    ("pdf-form-apply", index),
                                    "Apply value",
                                    p,
                                    ButtonVariant::Primary,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.apply_field(cx))),
                            )
                            .child(
                                ui::button(
                                    ("pdf-form-cancel", index),
                                    "Cancel",
                                    p,
                                    ButtonVariant::Ghost,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.field_dirty = false;
                                        if let Some(name) = this.selected_field.clone() {
                                            this.select_field(name, cx);
                                        }
                                        cx.emit(Changed);
                                    },
                                )),
                            ),
                    );
                    for (option_index, (value, label)) in field.options.iter().enumerate().take(200)
                    {
                        let name = field.name.clone();
                        let value = value.clone();
                        panel = panel.child(
                            ui::button(
                                (
                                    SharedString::from(format!("pdf-form-option-{index}")),
                                    option_index,
                                ),
                                label.clone(),
                                p,
                                ButtonVariant::Ghost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.field_dirty = false;
                                    this.edit(
                                        Edit::SetFieldValue {
                                            name: name.clone(),
                                            value: pdfcraft_engine::FieldValue::Choice(vec![
                                                value.clone(),
                                            ]),
                                        },
                                        cx,
                                    );
                                },
                            )),
                        );
                    }
                }
                pdfcraft_engine::FormFieldKind::CheckBox => {
                    let name = field.name.clone();
                    let checked = !field.value.is_empty();
                    panel = panel.child(
                        ui::button(
                            ("pdf-form-check", index),
                            if checked { "Checked" } else { "Unchecked" },
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit(
                                Edit::SetFieldValue {
                                    name: name.clone(),
                                    value: pdfcraft_engine::FieldValue::Check(!checked),
                                },
                                cx,
                            )
                        })),
                    );
                }
                pdfcraft_engine::FormFieldKind::Radio => {
                    for (option_index, widget) in field.widgets.iter().enumerate() {
                        let Some(value) = widget.on_state.clone() else {
                            continue;
                        };
                        let name = field.name.clone();
                        panel = panel.child(
                            ui::button(
                                (
                                    SharedString::from(format!("pdf-form-radio-{index}")),
                                    option_index,
                                ),
                                value.clone(),
                                p,
                                ButtonVariant::Secondary,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.edit(
                                        Edit::SetFieldValue {
                                            name: name.clone(),
                                            value: pdfcraft_engine::FieldValue::Radio(Some(
                                                value.clone(),
                                            )),
                                        },
                                        cx,
                                    )
                                },
                            )),
                        );
                    }
                }
                _ => {
                    panel = panel.child(ui::caption(
                        "This field requires a specialized signing or action control",
                        p,
                    ));
                }
            }
        }
        panel
    }
    fn run_tool(&mut self, command: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.comments.has_draft() {
            self.notice =
                Some("Post, apply, or cancel comment drafts before using another tool".into());
            cx.notify();
            return;
        }
        if let Some(tool) = crate::pdf::comment_preferences::CommentTool::from_command(command)
            .filter(|tool| crate::pdf::comment_preferences::GROUPS[2].contains(tool))
        {
            self.select_draw_tool(tool, cx);
            return;
        }
        self.cancel_drawing_tool();
        if command == "comment.hide_all" {
            self.toggle_comment_visibility(cx);
            return;
        }
        if command == "comment.summarize" {
            self.open_comment_summary(cx);
            return;
        }
        let page = self.page;
        if command == "print.dialog" {
            self.open_print_dialog(cx);
            return;
        }
        if self.route_form_data(command, cx) {
            return;
        }
        if self.route_form_tool(command, window, cx) {
            return;
        }
        if matches!(command, "optimize.reduce" | "optimize.advanced") {
            self.open_optimizer(command == "optimize.reduce", cx);
            window.focus(&self.focus);
            return;
        }
        if command == "page.boxes" {
            self.start_advanced("page.crop", cx);
            return;
        }
        if command == "page.combine" {
            cx.emit(CombineRequested);
            return;
        }
        if matches!(
            command,
            "page.crop" | "page.replace" | "page.split" | "protect.password" | "protect.remove"
        ) {
            self.start_advanced(command, cx);
            return;
        }
        match command {
            "page.organize" => {
                self.outline = false;
                self.forms = false;
                self.other_panel = Some("Page thumbnails");
                self.thumbnail_start = (self.page / 8) * 8;
                self.load_thumbnails(cx);
            }
            "page.rotate" => self.edit(
                Edit::RotatePages {
                    pages: vec![page],
                    degrees: 90,
                },
                cx,
            ),
            "page.duplicate" => self.edit(Edit::DuplicatePages { pages: vec![page] }, cx),
            "page.insert" => self.edit(
                Edit::InsertBlankPage {
                    at: page + 1,
                    width: 612.0,
                    height: 792.0,
                },
                cx,
            ),
            "page.delete" => {
                if self.info.pages.len() > 1 {
                    self.edit(Edit::DeletePages { pages: vec![page] }, cx);
                }
            }
            "page.extract" => self.export(PdfExport::PagePdf, "Extracted page.pdf", cx),
            "export.image" => self.export(PdfExport::Png, "Page.png", cx),
            "export.text" => self.export(PdfExport::Text, "Document.txt", cx),
            "export.docx" => self.export(PdfExport::Docx, "Document.docx", cx),
            "export.html" => self.export(PdfExport::Html, "Document.html", cx),
            "export.rtf" => self.export(PdfExport::Rtf, "Document.rtf", cx),
            "comment.highlight" => {
                self.mark_selection(Some(pdfcraft_engine::Markup::Highlight), cx)
            }
            "comment.underline" => {
                self.mark_selection(Some(pdfcraft_engine::Markup::Underline), cx)
            }
            "comment.strikeout" => {
                self.mark_selection(Some(pdfcraft_engine::Markup::StrikeOut), cx)
            }
            "comment.squiggly" => self.mark_selection(Some(pdfcraft_engine::Markup::Squiggly), cx),
            "redact.mark" => self.mark_selection(None, cx),
            "redact.pages" => {
                if let Some(info) = self.info.pages.get(page) {
                    let shape = pdfcraft_engine::Shape::Redact {
                        quads: vec![pdfcraft_engine::rect_quad(info.crop.map(f64::from))],
                        overlay: String::new(),
                        look: Default::default(),
                    };
                    self.add_annotation(shape, String::new(), cx);
                }
            }
            "redact.search" => {
                self.search_visible = true;
                self.search.focus_handle(cx).focus(window);
                self.notice = Some("Find text, then choose Mark search matches. Review marks before Apply redactions.".into());
            }
            "redact.apply" | "redact.sanitize" | "comment.flatten" => {
                let command = command.to_owned();
                let message = match command.as_str() {
                    "redact.apply" => "Apply all redaction marks?",
                    "redact.sanitize" => "Remove hidden information from this document?",
                    _ => "Flatten comments into page content?",
                };
                let prompt = window.prompt(gpui::PromptLevel::Warning, message, Some("Changes remain in this session until Save Copy. Review the output before sharing it."), &["Cancel", "Apply"], cx);
                cx.spawn(async move |this, cx| {
                    if let Ok(1) = prompt.await {
                        let _ = this.update(cx, |this, cx| {
                            this.edit(
                                match command.as_str() {
                                    "redact.apply" => Edit::ApplyRedactions { pages: None },
                                    "redact.sanitize" => Edit::Sanitize,
                                    _ => Edit::Flatten {
                                        comments: true,
                                        fields: false,
                                    },
                                },
                                cx,
                            )
                        });
                    }
                })
                .detach();
            }
            "ocr.recognize" => self.mutate(move |document| document.recognize_page(page), cx),
            "comment.note"
            | "comment.freetext"
            | "edit.text"
            | "edit.watermark"
            | "edit.header_footer"
            | "sign.fill.text"
            | "sign.fill.signature"
            | "sign.fill.initials" => {
                self.tool_prompt = Some(command.to_owned());
                self.tool_input
                    .update(cx, |input, cx| input.set_text("", cx));
                self.tool_input.focus_handle(cx).focus(window);
            }
            _ => self.notice = Some("This tool is not available in this preview".into()),
        }
        cx.notify();
    }
    fn add_annotation(
        &mut self,
        shape: pdfcraft_engine::Shape,
        contents: String,
        cx: &mut Context<Self>,
    ) {
        let style = self.comments.preferences.style_for_shape(&shape);
        self.edit(
            Edit::AddAnnotation(pdfcraft_engine::NewAnnotation {
                page: self.page,
                shape,
                style,
                contents,
                author: self.comments.preferences.author.clone(),
            }),
            cx,
        );
    }
    fn mark_selection(&mut self, kind: Option<pdfcraft_engine::Markup>, cx: &mut Context<Self>) {
        let (Some(page), Some(range), Some(info)) = (
            self.current(),
            self.selection_range(),
            self.info.pages.get(self.page),
        ) else {
            self.notice = Some("Select text on the page first".into());
            cx.notify();
            return;
        };
        let quads = page
            .text
            .line_rects(range)
            .into_iter()
            .map(|rect| info.view_rect_to_quad(rect))
            .collect();
        let shape = match kind {
            Some(kind) => pdfcraft_engine::Shape::TextMarkup { kind, quads },
            None => pdfcraft_engine::Shape::Redact {
                quads,
                overlay: String::new(),
                look: Default::default(),
            },
        };
        self.add_annotation(shape, String::new(), cx);
    }
    fn mark_search_matches(&mut self, cx: &mut Context<Self>) {
        if self.matches.is_empty() {
            return;
        }
        let edits = self
            .matches
            .iter()
            .filter_map(|found| {
                let info = self.info.pages.get(found.page)?;
                let shape = pdfcraft_engine::Shape::Redact {
                    quads: found
                        .rectangles
                        .iter()
                        .map(|rect| {
                            pdfcraft_engine::rect_quad(info.view_rect_to_user(*rect).map(f64::from))
                        })
                        .collect(),
                    overlay: String::new(),
                    look: Default::default(),
                };
                let style = self.comments.preferences.style_for_shape(&shape);
                Some(Edit::AddAnnotation(pdfcraft_engine::NewAnnotation {
                    page: found.page,
                    shape,
                    style,
                    contents: String::new(),
                    author: self.comments.preferences.author.clone(),
                }))
            })
            .collect();
        self.edit(
            Edit::Batch {
                label: "Mark search matches for redaction".into(),
                edits,
            },
            cx,
        );
    }
    fn apply_tool_text(&mut self, cx: &mut Context<Self>) {
        let Some(command) = self.tool_prompt.clone() else {
            return;
        };
        let text = self.tool_input.read(cx).text().to_owned();
        if text.trim().is_empty() {
            self.notice = Some("Enter the text to add".into());
            cx.notify();
            return;
        }
        if text.len() > 16_384 {
            self.notice = Some("Use at most 16,384 bytes for this text".into());
            cx.notify();
            return;
        }
        let Some(info) = self.info.pages.get(self.page) else {
            return;
        };
        let point = info.view_to_user(36.0, 72.0).map(f64::from);
        let rect = info
            .view_rect_to_user([36.0, 72.0, info.width.min(360.0), 132.0])
            .map(f64::from);
        match command.as_str() {
            "comment.note" => self.add_annotation(
                pdfcraft_engine::Shape::Note {
                    at: point,
                    icon: Default::default(),
                },
                text,
                cx,
            ),
            "comment.freetext" | "sign.fill.text" => self.add_annotation(
                pdfcraft_engine::Shape::TextBox {
                    rect,
                    font_size: 12.0,
                },
                text,
                cx,
            ),
            "edit.text" => self.edit(
                Edit::AddText {
                    page: self.page,
                    text: pdfcraft_engine::AddedText {
                        rect: [36.0, 72.0, 360.0, 132.0],
                        text,
                        ..Default::default()
                    },
                },
                cx,
            ),
            "edit.watermark" => self.edit(
                Edit::AddWatermark {
                    pages: (0..self.info.pages.len()).collect(),
                    settings: pdfcraft_engine::Watermark {
                        text,
                        ..Default::default()
                    },
                    replace: false,
                    file: None,
                },
                cx,
            ),
            "edit.header_footer" => {
                let mut settings = pdfcraft_engine::HeaderFooter::default();
                settings.text[4] = text;
                self.edit(
                    Edit::AddHeaderFooter {
                        pages: (0..self.info.pages.len()).collect(),
                        settings,
                        replace: false,
                    },
                    cx,
                );
            }
            "sign.fill.signature" | "sign.fill.initials" => {
                if let Some(shape) = pdfcraft_engine::typed_signature_shape(
                    point,
                    &text,
                    28.0,
                    i64::from(info.rotation),
                ) {
                    self.add_annotation(shape, String::new(), cx);
                } else {
                    self.notice = Some("The signature font cannot draw that text".into());
                }
            }
            _ => {}
        }
    }
    fn export(&mut self, format: PdfExport, name: &str, cx: &mut Context<Self>) {
        if self.busy {
            self.notice = Some("Wait for the current PDF operation to finish".into());
            cx.notify();
            return;
        }
        let directory = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let receiver = cx.prompt_for_new_path(&directory, Some(name));
        let page = self.page;
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = receiver.await {
                let _ = this.update(cx, |this, cx| {
                    if this.busy {
                        this.notice =
                            Some("Wait for the current PDF operation, then export again".into());
                        cx.notify();
                        return;
                    }
                    this.busy = true;
                    let session = this.session.clone();
                    let task = cx.background_executor().spawn(async move {
                        session
                            .lock()
                            .map_err(|_| "The PDF session could not be accessed".to_owned())?
                            .export_copy(&path, format, page)
                            .map(|_| path)
                    });
                    cx.spawn(async move |this, cx| {
                        let result = task.await;
                        let _ = this.update(cx, |this, cx| {
                            this.busy = false;
                            this.notice = Some(match result {
                                Ok(path) => format!("Exported {}", path.display()),
                                Err(error) => error,
                            });
                            if this.pending {
                                this.pending = false;
                                this.load_page(cx);
                            }
                            cx.notify();
                        });
                    })
                    .detach();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn print(&mut self, cx: &mut Context<Self>) {
        self.open_print_dialog(cx);
    }

    fn multi_page(
        &self,
        page: usize,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        // Retain the active page's geometry through drag-triggered renders;
        // a fresh cell would leave pointer handlers reading the old position
        // after scrolling a continuous page during a gesture.
        let geometry = if page == self.page {
            self.canvas_bounds.clone()
        } else {
            Rc::new(RefCell::new(None))
        };
        let pointer_geometry = geometry.clone();
        let mut surface = div()
            .id(("pdf-layout-page", page))
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(scaled(8.0));
        if let (Some(cached), Some(info)) = (self.cached(page), self.info.pages.get(page)) {
            let image = cached.image.clone();
            let base = (info.width, info.height);
            let rotation = self.view_rotation;
            let display = if rotation % 180 == 0 {
                base
            } else {
                (base.1, base.0)
            };
            let selection = if page == self.page {
                self.selection_range()
                    .map(|range| cached.text.line_rects(range))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let highlight = self
                .matches
                .get(self.match_index)
                .filter(|found| found.page == page)
                .map(|found| found.rectangles.clone())
                .unwrap_or_default();
            let stroke = if page == self.page {
                self.stroke.clone()
            } else {
                Vec::new()
            };
            let fields = self.prepare_shapes(page);
            let comment_overlay = self.comment_overlay(page);
            let draw_preview = self.drawing_preview(page);
            let active = page == self.page;
            let zoom = self.viewport_zoom.clone();
            let owner = cx.weak_entity();
            surface = surface.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| {
                        let fitted = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                        *geometry.borrow_mut() = Some(fitted);
                        if active {
                            let shown = f32::from(fitted.size.width) / display.0 / 1.25;
                            if (zoom.get() - shown).abs() > 0.005 {
                                zoom.set(shown);
                                let owner = owner.clone();
                                cx.defer(move |cx| {
                                    let _ = owner.update(cx, |_, cx| cx.notify());
                                });
                            }
                        }
                        let _ = window.paint_image(fitted, Default::default(), image, 0, false);
                        let transform = |x: f32, y: f32| match rotation {
                            90 => [base.1 - y, x],
                            180 => [base.0 - x, base.1 - y],
                            270 => [y, base.0 - x],
                            _ => [x, y],
                        };
                        let sx = fitted.size.width / display.0;
                        let sy = fitted.size.height / display.1;
                        window.with_content_mask(
                            Some(gpui::ContentMask { bounds: fitted }),
                            |window| {
                                comments_view::canvas::paint_overlay(
                                    &comment_overlay,
                                    |at| {
                                        let at = transform(at[0], at[1]);
                                        fitted.origin + point(sx * at[0], sy * at[1])
                                    },
                                    window,
                                );
                                comments_view::draw_view::paint_drawing(
                                    &draw_preview,
                                    |at| {
                                        let at = transform(at[0], at[1]);
                                        fitted.origin + point(sx * at[0], sy * at[1])
                                    },
                                    f32::from(sx),
                                    window,
                                );
                                forms_view::paint_field_overlays(
                                    &fields,
                                    |at| {
                                        let at = transform(at[0], at[1]);
                                        fitted.origin + point(sx * at[0], sy * at[1])
                                    },
                                    window,
                                    cx,
                                );
                            },
                        );
                        for (rect, color) in highlight
                            .into_iter()
                            .map(|rect| (rect, 0xf4cb4260))
                            .chain(selection.into_iter().map(|rect| (rect, 0x438cdf60)))
                        {
                            let a = transform(rect[0], rect[1]);
                            let b = transform(rect[2], rect[3]);
                            window.paint_quad(fill(
                                gpui::Bounds::new(
                                    fitted.origin + point(sx * a[0].min(b[0]), sy * a[1].min(b[1])),
                                    size(sx * (a[0] - b[0]).abs(), sy * (a[1] - b[1]).abs()),
                                ),
                                gpui::rgba(color),
                            ));
                        }
                        if stroke.len() > 1 {
                            let mut path = gpui::PathBuilder::stroke(px(2.0));
                            for (index, point) in stroke.into_iter().enumerate() {
                                let point = transform(point[0], point[1]);
                                let point =
                                    fitted.origin + gpui::point(sx * point[0], sy * point[1]);
                                if index == 0 {
                                    path.move_to(point);
                                } else {
                                    path.line_to(point);
                                }
                            }
                            if let Ok(path) = path.build() {
                                window.paint_path(path, p.accent);
                            }
                        }
                    },
                )
                .flex_1()
                .w_full(),
            );
        } else {
            surface = surface.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(ui::caption(
                        self.render_errors
                            .get(&page)
                            .cloned()
                            .unwrap_or_else(|| "Rendering page…".into()),
                        p,
                    )),
            );
        }
        surface
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    this.focus.focus(window);
                    if this.page != page {
                        if this.comments.has_draft() {
                            this.notice = Some("Post, apply, or cancel the current comment draft before selecting another page.".into());
                            cx.notify();
                            return;
                        }
                        this.page = page;
                        this.selection = None;
                        this.page_input
                            .update(cx, |input, cx| input.set_text(&(page + 1).to_string(), cx));
                    }
                    this.canvas_bounds = pointer_geometry.clone();
                    if this.prepare_pointer_down(event, cx) {
                        return;
                    }
                    if this.comment_pointer_down(event, window, cx) {
                        return;
                    }
                    if this.hand {
                        let offset = if this.layout.continuous() {
                            this.multi_scroll.0.borrow().base_handle.offset()
                        } else {
                            this.scroll.offset()
                        };
                        this.pan_start = Some((event.position, offset));
                    } else if this.ink {
                        if let Some(point) = this.view_point(event.position) {
                            this.stroke = vec![point];
                        }
                    } else if let Some(glyph) = this.glyph_at(event.position) {
                        this.selection = Some((glyph, glyph));
                        this.selecting = true;
                    }
                    this.load_page(cx);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if this.prepare_pointer_move(event, cx) {
                    return;
                }
                if this.comment_pointer_move(event, cx) {
                    return;
                }
                if let Some((start, offset)) = this.pan_start {
                    let handle = if this.layout.continuous() {
                        this.multi_scroll.0.borrow().base_handle.clone()
                    } else {
                        this.scroll.clone()
                    };
                    handle.set_offset(offset + (event.position - start));
                    cx.notify();
                } else if this.ink && !this.stroke.is_empty() && this.stroke.len() < 8192 {
                    if let Some(point) = this.view_point(event.position) {
                        this.stroke.push(point);
                        cx.notify();
                    }
                } else if this.selecting {
                    if let (Some((anchor, _)), Some(glyph)) =
                        (this.selection, this.glyph_at(event.position))
                    {
                        this.selection = Some((anchor, glyph));
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                    if this.prepare_pointer_up(cx) {
                        return;
                    }
                    if this.comment_pointer_up(event.position, cx) {
                        return;
                    }
                    if !this.ink && !this.hand && this.selection.is_none_or(|(a, b)| a == b) {
                        this.activate_link(event.position, cx);
                    }
                    this.finish_pointer(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                    if !this.prepare_pointer_up(cx) && !this.comment_pointer_up(event.position, cx)
                    {
                        this.finish_pointer(cx);
                    }
                }),
            )
    }

    fn palette(&self) -> Palette {
        let mut p = Palette::new(self.dark, WorkspaceAccent::Reader);
        p.canvas = gpui::rgb(if self.dark { 0x121212 } else { 0xf2f2f2 }).into();
        p.surface = gpui::rgb(if self.dark { 0x1f1f1f } else { 0xfafafa }).into();
        p.line = gpui::rgb(if self.dark { 0x353535 } else { 0xe4e4e4 }).into();
        p.ink = gpui::rgb(if self.dark { 0xf4f4f4 } else { 0x1c1c1c }).into();
        p.muted = gpui::rgb(if self.dark { 0xbdbdbd } else { 0x575757 }).into();
        p
    }
    fn side_catalog(&self, p: Palette, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let group = pdfcraft_engine::catalog::TOOL_GROUPS
            .iter()
            .find(|g| g.id == self.tool_group);
        let mut panel = div()
            .id("pdf-tool-catalog")
            .flex()
            .flex_col()
            .gap(scaled(6.0))
            .w(scaled(208.0))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .overflow_y_scroll()
            .pl(scaled(14.0))
            .pr(scaled(10.0))
            .pt(scaled(12.0))
            .pb(scaled(10.0))
            .bg(p.surface)
            .border_r_1()
            .border_color(p.line)
            .child(
                ui::row()
                    .justify_between()
                    .h(scaled(26.0))
                    .child(
                        div()
                            .text_size(scaled(15.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(group.map_or("Tool catalog", |g| g.label)),
                    )
                    .child(
                        pdf_icon_button("pdf-catalog-back", "chevron-left", 26.0, false, p)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.tool_group.is_empty() {
                                    this.tools = false;
                                } else {
                                    this.tool_group.clear();
                                }
                                cx.notify();
                            })),
                    ),
            );
        if self.tool_search_visible {
            panel = panel
                .child(ui::caption("Find tools and commands", p))
                .child(
                    ui::row()
                        .child(div().flex_1().min_w_0().child(self.tool_search.clone()))
                        .child(
                            pdf_icon_button("pdf-tool-search-close", "x", 26.0, false, p).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.tool_search_visible = false;
                                    this.tool_search
                                        .update(cx, |input, cx| input.set_text("", cx));
                                    cx.notify();
                                }),
                            ),
                        ),
                );
            let query = self.tool_search.read(cx).text().trim().to_lowercase();
            if !query.is_empty() {
                let mut count = 0;
                for group in pdfcraft_engine::catalog::TOOL_GROUPS {
                    for section in group.sections {
                        for item in section.items {
                            if !format!("{} {} {}", group.label, item.label, item.command)
                                .to_lowercase()
                                .contains(&query)
                            {
                                continue;
                            }
                            count += 1;
                            let command = item.command;
                            panel = panel.child(
                                pdf_tool_row(
                                    SharedString::from(format!("pdf-tool-result-{command}")),
                                    item.label,
                                    item.icon,
                                    p,
                                )
                                .on_click(cx.listener(
                                    move |this, _, window, cx| this.run_tool(command, window, cx),
                                )),
                            );
                        }
                    }
                }
                if count == 0 {
                    panel = panel.child(ui::caption("No matching tools. Try another name.", p));
                }
                return panel;
            }
        }
        if let Some(group) = group {
            for section in group.sections {
                panel = panel.child(ui::caption(section.title, p));
                for item in section.items {
                    let command = item.command;
                    panel = panel.child(
                        pdf_tool_row(
                            SharedString::from(format!("pdf-tool-{command}")),
                            item.label,
                            item.icon,
                            p,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| this.run_tool(command, window, cx),
                        )),
                    );
                }
            }
            if group.id == "redact" {
                panel =
                    panel.child(
                        ui::button(
                            "pdf-apply-redactions",
                            "Apply redactions…",
                            p,
                            ButtonVariant::Primary,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.run_tool("redact.apply", window, cx)
                        })),
                    );
            }
            panel = panel
                .child(
                    ui::button("pdf-save", "Save Copy…", p, ButtonVariant::Secondary)
                        .on_click(cx.listener(|this, _, _, cx| this.save_copy(cx))),
                )
                .child(
                    ui::row()
                        .child(
                            ui::button("pdf-undo", "Undo", p, ButtonVariant::Ghost).on_click(
                                cx.listener(|this, _, _, cx| this.mutate(|doc| doc.undo(), cx)),
                            ),
                        )
                        .child(
                            ui::button("pdf-redo", "Redo", p, ButtonVariant::Ghost).on_click(
                                cx.listener(|this, _, _, cx| this.mutate(|doc| doc.redo(), cx)),
                            ),
                        ),
                );
        } else {
            for (label, ids) in [
                ("PDF TOOLS", pdfcraft_engine::catalog::PDF_TOOL_IDS),
                (
                    "EDITING & REVIEW",
                    pdfcraft_engine::catalog::DOCUMENT_TOOL_IDS,
                ),
            ] {
                panel = panel.child(
                    div()
                        .mt(scaled(12.0))
                        .mb(scaled(4.0))
                        .child(ui::caption(label, p)),
                );
                for id in ids {
                    if let Some(group) = pdfcraft_engine::catalog::TOOL_GROUPS
                        .iter()
                        .find(|g| g.id == *id)
                    {
                        let id = group.id;
                        panel = panel.child(
                            pdf_tool_row(
                                SharedString::from(format!("pdf-group-{id}")),
                                group.label,
                                group.icon,
                                p,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.tool_group = id.into();
                                    this.tool_prompt = None;
                                    cx.notify();
                                },
                            )),
                        );
                    }
                }
            }
        }
        panel
    }
    fn mode_bar(&self, p: Palette, compact: bool, cx: &mut Context<Self>) -> gpui::Div {
        let mut row = ui::row()
            .min_h(scaled(36.0))
            .flex_wrap()
            .flex_shrink_0()
            .px(scaled(10.0))
            .gap(scaled(2.0))
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            .child(
                pdf_tool_row("pdf-menu", "Menu", "panel-left", p)
                    .w(scaled(82.0))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.tools = !this.tools;
                        cx.notify();
                    })),
            );
        for (label, group) in [
            ("All tools", ""),
            ("Read", "read"),
            ("Edit", "edit"),
            ("Convert", "export"),
            ("E-Sign", "fill_sign"),
        ] {
            row = row.child(
                div()
                    .id(SharedString::from(format!("pdf-mode-{group}")))
                    .tab_index(0)
                    .flex()
                    .items_center()
                    .h(scaled(36.0))
                    .px(scaled(if compact { 6.0 } else { 10.0 }))
                    .text_size(scaled(13.5))
                    .font_weight(if self.tool_group == group {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::NORMAL
                    })
                    .when(self.tool_group == group, |v| {
                        v.border_b_2().border_color(p.ink)
                    })
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tool_group = group.into();
                        this.tools = group != "read";
                        cx.notify();
                    })),
            );
        }
        row = row.child(div().flex_1());
        if compact {
            row = row.child(
                pdf_icon_button("pdf-tool-search-open", "search", 32.0, false, p).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.tools = true;
                        this.tool_group.clear();
                        this.tool_search_visible = true;
                        this.tool_search.focus_handle(cx).focus(window);
                        cx.notify();
                    }),
                ),
            );
        } else {
            row = row.child(
                div()
                    .id("pdf-tool-search-open-wide")
                    .w(scaled(260.0))
                    .min_w_0()
                    .rounded(scaled(18.0))
                    .border_1()
                    .border_color(p.line)
                    .px(scaled(10.0))
                    .h(scaled(30.0))
                    .flex()
                    .items_center()
                    .gap(scaled(6.0))
                    .child(ui::icon("search", p.muted, 16.0))
                    .child(ui::caption("Find tools and commands", p))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            this.tools = true;
                            this.tool_group.clear();
                            this.tool_search_visible = true;
                            this.tool_search.focus_handle(cx).focus(window);
                            cx.notify();
                        }),
                    ),
            );
        }
        row.child(
            pdf_icon_button("pdf-properties", "info", 32.0, false, p).on_click(cx.listener(
                |this, _, _, cx| {
                    this.other_panel = Some("Properties");
                    cx.notify();
                },
            )),
        )
        .child(
            pdf_icon_button("pdf-save-icon", "save", 32.0, false, p)
                .on_click(cx.listener(|this, _, _, cx| this.save_copy(cx))),
        )
        .child(
            pdf_icon_button("pdf-print", "printer", 32.0, false, p)
                .on_click(cx.listener(|this, _, _, cx| this.print(cx))),
        )
    }
    fn reading_bar(&self, p: Palette, cx: &mut Context<Self>) -> gpui::Div {
        ui::row()
            .flex_wrap()
            .min_h(scaled(44.0))
            .flex_shrink_0()
            .gap(scaled(4.0))
            .px(scaled(12.0))
            .py(scaled(4.0))
            .bg(p.surface)
            .border_t_1()
            .border_color(p.line)
            .child(
                pdf_icon_button("pdf-prev", "chevron-left", 30.0, false, p).on_click(
                    cx.listener(|this, _, _, cx| this.go_to(this.page.saturating_sub(1), cx)),
                ),
            )
            .child(div().w(scaled(46.0)).child(self.page_input.clone()))
            .child(ui::caption(format!("/ {}", self.info.pages.len()), p))
            .child(
                pdf_icon_button("pdf-next", "chevron-right", 30.0, false, p)
                    .on_click(cx.listener(|this, _, _, cx| this.go_to(this.page + 1, cx))),
            )
            .child(div().flex_1().min_w(scaled(8.0)))
            .child(
                pdf_icon_button("pdf-zoom-out", "zoom-out", 30.0, false, p)
                    .on_click(cx.listener(|this, _, _, cx| this.zoom_by(0.8, cx))),
            )
            .child(ui::caption(
                format!(
                    "{:.0}%",
                    if self.fit {
                        self.viewport_zoom.get() * 100.0
                    } else {
                        self.zoom * 100.0
                    }
                ),
                p,
            ))
            .child(
                pdf_icon_button("pdf-zoom-in", "zoom-in", 30.0, false, p)
                    .on_click(cx.listener(|this, _, _, cx| this.zoom_by(1.25, cx))),
            )
            .child(
                div()
                    .id("pdf-fit")
                    .tab_index(0)
                    .px(scaled(6.0))
                    .text_size(scaled(12.0))
                    .cursor_pointer()
                    .child("Fit")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.comments.cancel_gesture();
                        this.fit = true;
                        this.fit_width = !this.fit_width;
                        this.load_page(cx);
                        cx.notify();
                    })),
            )
            .child(
                pdf_icon_button("pdf-rotate-view", "rotate-cw", 30.0, false, p).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.comments.cancel_gesture();
                        this.view_rotation = (this.view_rotation + 90) % 360;
                        this.selection = None;
                        this.load_page(cx);
                    }),
                ),
            )
            .child(
                pdf_icon_button("pdf-page-display", "rows-3", 30.0, false, p).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.layout_menu = !this.layout_menu;
                        cx.notify();
                    }),
                ),
            )
            .child(
                pdf_icon_button("pdf-fullscreen", "maximize", 30.0, false, p)
                    .on_click(cx.listener(|_, _, window, _| window.toggle_fullscreen())),
            )
    }
    fn right_rail(&self, p: Palette, cx: &mut Context<Self>) -> gpui::Div {
        let mut rail = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(scaled(4.0))
            .w(scaled(36.0))
            .flex_shrink_0()
            .h_full()
            .pt(scaled(6.0))
            .bg(p.surface)
            .border_l_1()
            .border_color(p.line)
            .child(
                pdf_icon_button("pdf-side-panel", "chevron-left", 34.0, false, p).on_click(
                    cx.listener(|this, _, _, cx| {
                        if this.outline || this.forms || this.other_panel.is_some() {
                            this.outline = false;
                            this.forms = false;
                            this.other_panel = None;
                        } else {
                            this.outline = true;
                        }
                        cx.notify();
                    }),
                ),
            );
        for (label, icon) in [
            ("Comments", "message-square-text"),
            ("Bookmarks", "bookmark"),
            ("Page thumbnails", "files"),
            ("Form fields", "text-cursor-input"),
            ("Layers", "layers"),
            ("Attachments", "paperclip"),
            ("Signatures", "signature"),
        ] {
            let active = match label {
                "Bookmarks" => self.outline,
                "Form fields" => self.forms,
                _ => self.other_panel == Some(label),
            };
            rail = rail.child(
                pdf_icon_button(
                    SharedString::from(format!("pdf-side-{icon}")),
                    icon,
                    34.0,
                    active,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.outline = false;
                    this.forms = false;
                    this.other_panel = None;
                    if !active {
                        match label {
                            "Bookmarks" => this.outline = true,
                            "Form fields" => this.forms = true,
                            _ => {
                                this.other_panel = Some(label);
                                if label == "Page thumbnails" {
                                    this.thumbnail_start = (this.page / 8) * 8;
                                    this.load_thumbnails(cx);
                                }
                            }
                        }
                    }
                    cx.notify();
                })),
            );
        }
        rail
    }
    fn quick_tools(&self, p: Palette, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let tools = div()
            .id("pdf-quick-tools")
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(scaled(2.0))
            .p(scaled(4.0))
            .rounded(scaled(12.0))
            .border_1()
            .border_color(p.line)
            .bg(if self.dark {
                gpui::rgb(0x262626)
            } else {
                gpui::rgb(0xffffff)
            })
            .shadow_sm()
            .child(
                pdf_icon_button(
                    "pdf-select",
                    "mouse-pointer-2",
                    32.0,
                    !self.hand && !self.ink && self.draw_tool().is_none(),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.cancel_drawing_tool();
                    this.advanced_focus = true;
                    this.comments.cancel_gesture();
                    this.hand = false;
                    this.ink = false;
                    cx.notify();
                })),
            )
            .child(
                pdf_icon_button("pdf-hand", "hand", 32.0, self.hand, p).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.cancel_drawing_tool();
                        this.advanced_focus = true;
                        this.comments.cancel_gesture();
                        this.hand = true;
                        this.ink = false;
                        cx.notify();
                    },
                )),
            )
            .child(
                pdf_icon_button("pdf-note", "message-square-plus", 32.0, false, p).on_click(
                    cx.listener(|this, _, window, cx| this.run_tool("comment.note", window, cx)),
                ),
            )
            .child(
                pdf_icon_button("pdf-highlight", "highlighter", 32.0, false, p).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.run_tool("comment.highlight", window, cx)
                    }),
                ),
            )
            .child(self.draw_group_button(p, cx))
            .child(
                pdf_icon_button("pdf-fill-sign", "signature", 32.0, false, p).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.run_tool("sign.fill.signature", window, cx)
                    }),
                ),
            )
            .child(self.drawing_style_controls(p, cx));
        div()
            .id("pdf-quick-tools-scroll")
            .absolute()
            .left(scaled(14.0))
            .top(scaled(14.0))
            .bottom(scaled(14.0))
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll()
            .child(tools)
    }
    fn finish_pointer(&mut self, cx: &mut Context<Self>) {
        self.selecting = false;
        self.pan_start = None;
        if self.ink && self.stroke.len() > 1 {
            if let Some(info) = self.info.pages.get(self.page) {
                let points = self
                    .stroke
                    .iter()
                    .map(|p| info.view_to_user(p[0], p[1]).map(f64::from))
                    .collect();
                self.stroke.clear();
                self.add_annotation(
                    pdfcraft_engine::Shape::Ink {
                        strokes: vec![points],
                    },
                    String::new(),
                    cx,
                );
            }
        }
        self.stroke.clear();
        cx.notify();
    }
}

impl Render for PdfView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.form_editor.focus_if_needed(window);
        self.comments.focus_if_needed(window);
        if let Some(dialog) = &mut self.print_dialog {
            dialog.focus_if_needed(window);
        }
        if let Some(optimizer) = &mut self.optimizer {
            optimizer.focus_if_needed(window);
        }
        if self.advanced_focus {
            if let Some(dialog) = &self.advanced_dialog {
                dialog.focus(window, cx);
            } else {
                window.focus(&self.focus);
            }
            self.advanced_focus = false;
        }
        if self.layout.continuous() {
            let state = self.multi_scroll.0.borrow();
            let y = f32::from(state.base_handle.offset().y);
            if (y - self.last_multi_y).abs() > 0.5
                && !self.selecting
                && !self.ink
                && !self.comments.dragging()
            {
                self.last_multi_y = y;
                if state.deferred_scroll_to_item.is_none() {
                    if let Some(item) = state.last_item_size {
                        let rows = self
                            .info
                            .pages
                            .len()
                            .div_ceil(if self.layout.facing() { 2 } else { 1 })
                            .max(1);
                        let row_height = f32::from(item.contents.height) / rows as f32;
                        let row = ((-y / row_height.max(1.0)).max(0.0)) as usize;
                        let page = (row * if self.layout.facing() { 2 } else { 1 })
                            .min(self.info.pages.len().saturating_sub(1));
                        if self.page / if self.layout.facing() { 2 } else { 1 } != row {
                            self.page = page;
                            self.page_input.update(cx, |input, cx| {
                                input.set_text(&(page + 1).to_string(), cx)
                            });
                        }
                    }
                }
            }
        }
        if self.other_panel == Some("Page thumbnails")
            && !self.info.pages.is_empty()
            && self.thumbnails.is_empty()
            && !self.thumbnail_busy
            && self.thumbnail_error.is_none()
        {
            self.load_thumbnails(cx);
        }
        let p = self.palette();
        let mut root =
            ui::workspace(p)
                .relative()
                .key_context(if self.draw_tool().is_some() {
                    "PdfView PdfDrawing"
                } else {
                    "PdfView"
                })
                .track_focus(&self.focus)
                .on_action(cx.listener(|this, _: &DrawCancel, window, cx| {
                    this.cancel_draw_action(window, cx)
                }))
                .on_action(cx.listener(|this, _: &DrawCycleFocus, window, cx| {
                    this.cycle_draw_focus(window, cx)
                }))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    if this.focus.is_focused(window) && !this.prepare_key(event, cx) {
                        this.comment_key(event, cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &PreviousPage, _, cx| {
                    this.go_to(this.page.saturating_sub(1), cx)
                }))
                .on_action(cx.listener(|this, _: &NextPage, _, cx| this.go_to(this.page + 1, cx)))
                .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.zoom_by(1.25, cx)))
                .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.zoom_by(0.8, cx)))
                .on_action(cx.listener(|this, _: &FitPage, _, cx| {
                    this.comments.cancel_gesture();
                    this.fit = true;
                    this.fit_width = false;
                    this.load_page(cx);
                }))
                .on_action(cx.listener(|this, _: &Find, window, cx| {
                    this.search_visible = true;
                    this.search.focus_handle(cx).focus(window);
                    cx.notify();
                }))
                .on_action(cx.listener(|this, _: &CopyPage, _, cx| this.copy_page(cx)))
                .on_action(cx.listener(|this, _: &CopySelection, _, cx| this.copy_selection(cx)))
                .on_action(cx.listener(|this, _: &Undo, _, cx| this.mutate(|doc| doc.undo(), cx)))
                .on_action(cx.listener(|this, _: &Redo, _, cx| this.mutate(|doc| doc.redo(), cx)))
                .on_action(cx.listener(|this, _: &Print, _, cx| this.print(cx)))
                .on_action(cx.listener(|this, _: &SaveCopy, _, cx| this.save_copy(cx)));
        if self.tools_mode {
            root =
                root.child(self.mode_bar(p, f32::from(window.viewport_size().width) < 1100.0, cx));
        }
        if self.layout_menu {
            let mut menu = ui::row()
                .flex_wrap()
                .px(scaled(12.0))
                .py(scaled(6.0))
                .bg(p.surface)
                .child(ui::caption("Page display", p));
            for (layout, label) in [
                (PdfLayout::Single, "Single page"),
                (PdfLayout::Continuous, "Continuous"),
                (PdfLayout::Facing, "Two pages"),
                (PdfLayout::ContinuousFacing, "Two pages continuous"),
            ] {
                menu = menu.child(
                    ui::button(
                        SharedString::from(format!("pdf-layout-{layout:?}")),
                        label,
                        p,
                        if self.layout == layout {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        },
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.comments.cancel_gesture();
                        this.layout = layout;
                        this.layout_menu = false;
                        this.visible_pages = if layout.facing() {
                            (this.page / 2 * 2)..(this.page / 2 * 2 + 2).min(this.info.pages.len())
                        } else {
                            this.page..(this.page + 1).min(this.info.pages.len())
                        };
                        if layout.continuous() {
                            this.multi_scroll.scroll_to_item_strict(
                                if layout.facing() {
                                    this.page / 2
                                } else {
                                    this.page
                                },
                                gpui::ScrollStrategy::Top,
                            );
                        }
                        this.load_visible(cx);
                        cx.notify();
                    })),
                );
            }
            root = root.child(menu);
        }
        if self.search_visible {
            root = root.child(
                ui::row()
                    .flex_wrap()
                    .p(scaled(8.0))
                    .bg(p.surface)
                    .child(div().w(scaled(220.0)).child(self.search.clone()))
                    .child(
                        ui::button("pdf-run-find", "Search", p, ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, cx| this.start_search(cx))),
                    )
                    .child(
                        ui::button("pdf-next-match", "Next match", p, ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, _, cx| this.next_match(cx))),
                    )
                    .when(self.editable && !self.matches.is_empty(), |v| {
                        v.child(
                            ui::button("pdf-mark-matches", "Mark matches", p, ButtonVariant::Ghost)
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.mark_search_matches(cx)),
                                ),
                        )
                    })
                    .child(
                        pdf_icon_button("pdf-close-find", "x", 28.0, false, p).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.search_visible = false;
                                this.search_cancel.store(true, Ordering::Relaxed);
                                cx.notify();
                            }),
                        ),
                    ),
            );
        }
        if self.tool_prompt.is_some() {
            root = root.child(
                ui::row()
                    .flex_wrap()
                    .p(scaled(8.0))
                    .bg(p.surface)
                    .child(ui::caption("Text to add", p))
                    .child(div().w(scaled(280.0)).child(self.tool_input.clone()))
                    .child(
                        ui::button("pdf-tool-add", "Add", p, ButtonVariant::Primary)
                            .on_click(cx.listener(|this, _, _, cx| this.apply_tool_text(cx))),
                    )
                    .child(
                        pdf_icon_button("pdf-close-tool-prompt", "x", 28.0, false, p).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.tool_prompt = None;
                                cx.notify();
                            }),
                        ),
                    ),
            );
        }
        if let Some(notice) = &self.notice {
            root = root.child(
                div()
                    .px(scaled(12.0))
                    .py(scaled(4.0))
                    .child(ui::caption(notice.clone(), p)),
            );
        }
        let mut main = div().flex().flex_1().min_h_0().min_w_0().overflow_hidden();
        if self.tools_mode && self.tools {
            main = main.child(self.side_catalog(p, cx));
        }
        let mut center = div().flex().flex_col().flex_1().min_w_0().min_h_0();
        let mut stage = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(p.canvas)
            .overflow_hidden();
        if self.layout != PdfLayout::Single && !self.info.pages.is_empty() {
            let per_row = if self.layout.facing() { 2 } else { 1 };
            let width = f32::from(window.viewport_size().width) / 1.25
                - if self.tools_mode && self.tools {
                    208.0
                } else {
                    0.0
                }
                - if self.outline || self.forms || self.other_panel.is_some() {
                    208.0
                } else {
                    0.0
                }
                - 36.0
                - 90.0;
            let width = width.max(100.0);
            if self.layout.continuous() {
                let max_ratio = self
                    .info
                    .pages
                    .iter()
                    .map(|page| {
                        if self.view_rotation % 180 == 0 {
                            page.height / page.width
                        } else {
                            page.width / page.height
                        }
                    })
                    .filter(|ratio| ratio.is_finite())
                    .fold(1.0_f32, f32::max)
                    .min(8.0);
                let page_width = if self.fit {
                    width / per_row as f32
                } else {
                    self.info
                        .pages
                        .iter()
                        .map(|page| {
                            if self.view_rotation % 180 == 0 {
                                page.width
                            } else {
                                page.height
                            }
                        })
                        .fold(1.0_f32, f32::max)
                        * self.zoom
                };
                let content_width = if self.fit {
                    width + 90.0
                } else {
                    page_width * per_row as f32 + 90.0 + 16.0 * per_row as f32
                };
                let row_height = if self.fit && !self.fit_width {
                    (f32::from(window.viewport_size().height) / 1.25 - 210.0).max(200.0)
                } else {
                    (page_width * max_ratio + 16.0).clamp(180.0, 6000.0)
                };
                let rows = self.info.pages.len().div_ceil(per_row);
                stage = stage.child(
                    gpui::uniform_list(
                        "pdf-continuous-pages",
                        rows,
                        cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                            this.visible_pages = (range.start * per_row)
                                ..(range.end * per_row).min(this.info.pages.len());
                            this.load_visible(cx);
                            range
                                .map(|row| {
                                    let mut pages = div()
                                        .id(("pdf-layout-row", row))
                                        .flex()
                                        .gap(scaled(8.0))
                                        .pl(scaled(70.0))
                                        .pr(scaled(20.0))
                                        .h(scaled(row_height))
                                        .w(scaled(content_width));
                                    for page in row * per_row
                                        ..((row + 1) * per_row).min(this.info.pages.len())
                                    {
                                        pages = pages.child(this.multi_page(page, p, cx));
                                    }
                                    if per_row == 2 && row * per_row + 1 >= this.info.pages.len() {
                                        pages = pages.child(div().flex_1());
                                    }
                                    pages
                                })
                                .collect()
                        }),
                    )
                    .track_scroll(self.multi_scroll.clone())
                    .with_horizontal_sizing_behavior(
                        gpui::ListHorizontalSizingBehavior::Unconstrained,
                    )
                    .flex_1()
                    .w_full()
                    .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify())),
                );
            } else {
                let first = self.page / 2 * 2;
                self.visible_pages = first..(first + 2).min(self.info.pages.len());
                self.load_visible(cx);
                let mut pages = div()
                    .flex()
                    .gap(scaled(8.0))
                    .pl(scaled(70.0))
                    .pr(scaled(20.0))
                    .py(scaled(20.0))
                    .size_full();
                for page in self.visible_pages.clone() {
                    pages = pages.child(self.multi_page(page, p, cx));
                }
                if first + 1 >= self.info.pages.len() {
                    pages = pages.child(div().flex_1());
                }
                if self.fit {
                    stage = stage.child(pages);
                } else {
                    let mut max_width = 0.0_f32;
                    let mut max_height = 0.0_f32;
                    for page in self.visible_pages.clone() {
                        let info = &self.info.pages[page];
                        let (width, height) = if self.view_rotation % 180 == 0 {
                            (info.width, info.height)
                        } else {
                            (info.height, info.width)
                        };
                        max_width = max_width.max(width);
                        max_height = max_height.max(height);
                    }
                    pages = pages
                        .w(scaled(max_width * self.zoom * 2.0 + 130.0))
                        .h(scaled(max_height * self.zoom + 56.0))
                        .flex_shrink_0();
                    stage = stage.child(
                        div()
                            .id("pdf-facing-scroll")
                            .size_full()
                            .overflow_scroll()
                            .track_scroll(&self.scroll)
                            .child(pages),
                    );
                }
            }
        } else if let Some(current) = self.current() {
            let image = current.image.clone();
            let base = self
                .info
                .pages
                .get(self.page)
                .map(|p| (p.width, p.height))
                .unwrap_or((612.0, 792.0));
            let rotation = self.view_rotation;
            let display = if rotation % 180 == 0 {
                base
            } else {
                (base.1, base.0)
            };
            let highlight = self
                .matches
                .get(self.match_index)
                .filter(|m| m.page == self.page)
                .map(|m| m.rectangles.clone())
                .unwrap_or_default();
            let selection = self
                .selection_range()
                .map(|r| current.text.line_rects(r))
                .unwrap_or_default();
            let fields = self.prepare_shapes(self.page);
            let comment_overlay = self.comment_overlay(self.page);
            let draw_preview = self.drawing_preview(self.page);
            let geometry = self.canvas_bounds.clone();
            let zoom = self.viewport_zoom.clone();
            let owner = cx.weak_entity();
            let stroke = self.stroke.clone();
            let measured_width = self.single_width.clone();
            let raw_geometry = self.raw_canvas_bounds.clone();
            let fit_width = self.fit && self.fit_width;
            let drawing = canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| {
                    *raw_geometry.borrow_mut() = Some(bounds);
                    let width = f32::from(bounds.size.width);
                    if fit_width
                        && width.is_finite()
                        && width > 1.0
                        && (measured_width.get() - width).abs() > 0.5
                    {
                        measured_width.set(width);
                        let owner = owner.clone();
                        cx.defer(move |cx| {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        });
                    }
                    let fitted = ObjectFit::Contain.get_bounds(bounds, image.size(0));
                    *geometry.borrow_mut() = Some(fitted);
                    let shown = f32::from(fitted.size.width) / display.0 / 1.25;
                    if shown.is_finite() && shown > 0.0 && (zoom.get() - shown).abs() > 0.005 {
                        zoom.set(shown);
                        let owner = owner.clone();
                        cx.defer(move |cx| {
                            let _ = owner.update(cx, |_, cx| cx.notify());
                        });
                    }
                    if let Err(error) =
                        window.paint_image(fitted, Default::default(), image, 0, false)
                    {
                        eprintln!("Could not display PDF: {error}");
                    }
                    let transform = |x: f32, y: f32| match rotation {
                        90 => [base.1 - y, x],
                        180 => [base.0 - x, base.1 - y],
                        270 => [y, base.0 - x],
                        _ => [x, y],
                    };
                    let sx = fitted.size.width / display.0;
                    let sy = fitted.size.height / display.1;
                    window.with_content_mask(
                        Some(gpui::ContentMask { bounds: fitted }),
                        |window| {
                            comments_view::canvas::paint_overlay(
                                &comment_overlay,
                                |at| {
                                    let at = transform(at[0], at[1]);
                                    fitted.origin + point(sx * at[0], sy * at[1])
                                },
                                window,
                            );
                            comments_view::draw_view::paint_drawing(
                                &draw_preview,
                                |at| {
                                    let at = transform(at[0], at[1]);
                                    fitted.origin + point(sx * at[0], sy * at[1])
                                },
                                f32::from(sx),
                                window,
                            );
                            forms_view::paint_field_overlays(
                                &fields,
                                |at| {
                                    let at = transform(at[0], at[1]);
                                    fitted.origin + point(sx * at[0], sy * at[1])
                                },
                                window,
                                cx,
                            );
                        },
                    );
                    for (rect, color) in highlight
                        .into_iter()
                        .map(|r| (r, 0xf4cb4260))
                        .chain(selection.into_iter().map(|r| (r, 0x438cdf60)))
                    {
                        let a = transform(rect[0], rect[1]);
                        let b = transform(rect[2], rect[3]);
                        window.paint_quad(fill(
                            gpui::Bounds::new(
                                point(
                                    fitted.origin.x + sx * a[0].min(b[0]),
                                    fitted.origin.y + sy * a[1].min(b[1]),
                                ),
                                size(sx * (a[0] - b[0]).abs(), sy * (a[1] - b[1]).abs()),
                            ),
                            gpui::rgba(color),
                        ));
                    }
                    if let Some(first) = stroke.first() {
                        let mut path = gpui::PathBuilder::stroke(px(2.0));
                        let a = transform(first[0], first[1]);
                        path.move_to(point(
                            fitted.origin.x + sx * a[0],
                            fitted.origin.y + sy * a[1],
                        ));
                        for p in stroke.iter().skip(1) {
                            let a = transform(p[0], p[1]);
                            path.line_to(point(
                                fitted.origin.x + sx * a[0],
                                fitted.origin.y + sy * a[1],
                            ));
                        }
                        if let Ok(path) = path.build() {
                            window.paint_path(path, p.accent);
                        }
                    }
                },
            );
            let mut viewport = div()
                .id("pdf-canvas-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .pl(scaled(70.0))
                .pr(scaled(70.0))
                .pt(scaled(28.0))
                .pb(scaled(20.0))
                .track_scroll(&self.scroll)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                        this.focus.focus(window);
                        if this.prepare_pointer_down(event, cx) {
                            return;
                        }
                        if this.comment_pointer_down(event, window, cx) {
                            return;
                        }
                        if this.hand {
                            this.pan_start = Some((event.position, this.scroll.offset()));
                        } else if this.ink {
                            if let Some(point) = this.view_point(event.position) {
                                this.stroke = vec![point];
                            }
                        } else if let Some(glyph) = this.glyph_at(event.position) {
                            this.selection = Some((glyph, glyph));
                            this.selecting = true;
                        }
                        cx.notify();
                    }),
                )
                .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                    if this.prepare_pointer_move(event, cx) {
                        return;
                    }
                    if this.comment_pointer_move(event, cx) {
                        return;
                    }
                    if let Some((start, offset)) = this.pan_start {
                        this.scroll.set_offset(offset + (event.position - start));
                        cx.notify();
                    } else if this.ink && !this.stroke.is_empty() {
                        if this.stroke.len() < 8192 {
                            if let Some(point) = this.view_point(event.position) {
                                this.stroke.push(point);
                                cx.notify();
                            }
                        }
                    } else if this.selecting {
                        if let (Some((anchor, _)), Some(glyph)) =
                            (this.selection, this.glyph_at(event.position))
                        {
                            this.selection = Some((anchor, glyph));
                            cx.notify();
                        }
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                        if this.prepare_pointer_up(cx) {
                            return;
                        }
                        if this.comment_pointer_up(event.position, cx) {
                            return;
                        }
                        if !this.ink && !this.hand && this.selection.is_none_or(|(a, b)| a == b) {
                            this.activate_link(event.position, cx);
                        }
                        this.finish_pointer(cx);
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                        if !this.prepare_pointer_up(cx)
                            && !this.comment_pointer_up(event.position, cx)
                        {
                            this.finish_pointer(cx);
                        }
                    }),
                );
            if self.fit && self.fit_width {
                viewport = viewport.overflow_scroll().child(
                    // Give the canvas its own definite height. A percentage-height child
                    // of this block can resolve to zero after an async notice changes
                    // the surrounding flex layout (native Save reproduced this).
                    drawing
                        .w_full()
                        .h(px(
                            (self.single_width.get() * display.1 / display.0).max(1.0)
                        ))
                        .flex_shrink_0(),
                );
            } else if self.fit {
                viewport = viewport.overflow_hidden().child(drawing.flex_1().w_full());
            } else {
                viewport = viewport.overflow_scroll().child(
                    drawing
                        .w(scaled(display.0 * self.zoom))
                        .h(scaled(display.1 * self.zoom))
                        .flex_shrink_0(),
                );
            }
            stage = stage.child(viewport);
        } else {
            stage = stage.child(ui::empty_state(
                if self.busy {
                    "Rendering page…"
                } else {
                    "Page unavailable"
                },
                "",
                p,
            ));
        }
        stage = stage
            .child(self.measure_draw_stage())
            .child(self.quick_tools(p, cx))
            .child(self.drawing_popup(cx));
        center = center.child(stage).child(self.reading_bar(p, cx));
        main = main.child(center);
        if self.outline {
            let mut panel = ui::column()
                .id("pdf-outline-scroll")
                .w(scaled(208.0))
                .flex_shrink_0()
                .h_full()
                .overflow_y_scroll()
                .p(scaled(12.0))
                .bg(p.surface)
                .border_l_1()
                .border_color(p.line)
                .child(ui::section_header("Bookmarks", p));
            let mut entries = Vec::new();
            flatten_outline(&self.info.outline, 0, &mut entries);
            if entries.is_empty() {
                panel = panel.child(ui::caption("No bookmarks", p));
            }
            for (index, (depth, title, page)) in entries.into_iter().enumerate() {
                if let Some(page) = page {
                    panel = panel.child(
                        pdf_tool_row(("pdf-bookmark", index), title, "bookmark", p)
                            .ml(scaled((depth.min(4) * 8) as f32))
                            .on_click(cx.listener(move |this, _, _, cx| this.go_to(page, cx))),
                    );
                }
            }
            main = main.child(panel);
        }
        if self.forms {
            main = main.child(if self.form_editor.active {
                self.form_management_panel(p, cx)
            } else {
                self.fields_panel(p, cx)
            });
        }
        if let Some(title) = self.other_panel {
            let mut panel = ui::column()
                .id("pdf-info-panel")
                .w(scaled(208.0))
                .flex_shrink_0()
                .h_full()
                .overflow_y_scroll()
                .p(scaled(12.0))
                .bg(p.surface)
                .border_l_1()
                .border_color(p.line)
                .child(ui::section_header(title, p));
            match title {
                "Page thumbnails" => {
                    panel = panel.child(
                        ui::row()
                            .child(
                                pdf_icon_button(
                                    "pdf-thumbnails-previous",
                                    "chevron-left",
                                    28.0,
                                    false,
                                    p,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.thumbnail_start =
                                            this.thumbnail_start.saturating_sub(8);
                                        this.load_thumbnails(cx);
                                    },
                                )),
                            )
                            .child(ui::caption(
                                format!(
                                    "{}–{} / {}",
                                    self.thumbnail_start + 1,
                                    (self.thumbnail_start + 8).min(self.info.pages.len()),
                                    self.info.pages.len()
                                ),
                                p,
                            ))
                            .child(
                                pdf_icon_button(
                                    "pdf-thumbnails-next",
                                    "chevron-right",
                                    28.0,
                                    false,
                                    p,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if this.thumbnail_start + 8 < this.info.pages.len() {
                                            this.thumbnail_start += 8;
                                            this.load_thumbnails(cx);
                                        }
                                    },
                                )),
                            ),
                    );
                    if self.thumbnail_busy {
                        panel = panel.child(ui::caption("Loading page thumbnails…", p));
                    }
                    if let Some(error) = &self.thumbnail_error {
                        panel = panel.child(ui::caption(error.clone(), p));
                    }
                    for (index, image) in &self.thumbnails {
                        let index = *index;
                        let image = image.clone();
                        let info = &self.info.pages[index];
                        panel = panel.child(
                            div()
                                .id(("pdf-page-link", index))
                                .tab_index(0)
                                .flex()
                                .flex_col()
                                .gap(scaled(4.0))
                                .p(scaled(6.0))
                                .rounded(scaled(6.0))
                                .border_1()
                                .border_color(if index == self.page { p.accent } else { p.line })
                                .hover(move |view| view.bg(p.hover))
                                .cursor_pointer()
                                .child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, (), window, _| {
                                            let bounds = ObjectFit::Contain
                                                .get_bounds(bounds, image.size(0));
                                            let _ = window.paint_image(
                                                bounds,
                                                Default::default(),
                                                image,
                                                0,
                                                false,
                                            );
                                        },
                                    )
                                    .w_full()
                                    .h(scaled(150.0))
                                    .flex_shrink_0(),
                                )
                                .child(ui::caption(format!("Page {}", info.label), p))
                                .on_click(cx.listener(move |this, _, _, cx| this.go_to(index, cx))),
                        );
                    }
                }
                "Layers" => {
                    if self.info.layers.is_empty() {
                        panel = panel.child(ui::caption("This document has no layers.", p));
                    }
                    for (index, layer) in self.info.layers.iter().enumerate() {
                        let visible = layer.visible;
                        panel = panel.child(
                            pdf_tool_row(
                                ("pdf-layer", index),
                                layer.name.clone(),
                                if visible { "eye" } else { "eye-off" },
                                p,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if !this.busy {
                                        this.cache.clear();
                                        this.matches.clear();
                                        this.selection = None;
                                        this.mutate(
                                            move |document| {
                                                document.set_layer_visible(index, !visible)
                                            },
                                            cx,
                                        );
                                    }
                                },
                            )),
                        );
                    }
                }
                "Attachments" => {
                    if self.info.attachments.is_empty() {
                        panel = panel.child(ui::caption("This document has no attachments.", p));
                    }
                    for (index, item) in self.info.attachments.iter().enumerate() {
                        let name = std::path::Path::new(&item.name)
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .filter(|name| !name.is_empty())
                            .unwrap_or_else(|| "Attachment".into());
                        panel = panel.child(
                            ui::column()
                                .min_w_0()
                                .pb(scaled(8.0))
                                .child(ui::caption(item.name.clone(), p))
                                .child(ui::caption(item.description.clone().unwrap_or_default(), p))
                                .child(
                                    ui::button(
                                        ("pdf-save-attachment", index),
                                        "Save attachment…",
                                        p,
                                        ButtonVariant::Secondary,
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.export(PdfExport::Attachment(index), &name, cx)
                                        },
                                    )),
                                ),
                        );
                    }
                }
                "Comments" => {
                    panel = panel.child(self.comments_panel(cx));
                }
                "Signatures" => {
                    if self.signatures.is_empty() {
                        panel =
                            panel.child(ui::caption("This document has no signature fields.", p));
                    }
                    for (index, signature) in self.signatures.iter().enumerate() {
                        let page = signature.page;
                        let mut entry = ui::column()
                            .min_w_0()
                            .pb(scaled(10.0))
                            .border_b_1()
                            .border_color(p.line)
                            .child(
                                pdf_tool_row(
                                    ("pdf-signature", index),
                                    signature.field.clone(),
                                    "signature",
                                    p,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(page) = page {
                                            this.go_to(page, cx)
                                        }
                                    },
                                )),
                            )
                            .child(ui::caption(signature.summary(), p));
                        for detail in [&signature.signer, &signature.date, &signature.reason]
                            .into_iter()
                            .flatten()
                        {
                            entry = entry.child(ui::caption(detail.clone(), p));
                        }
                        for detail in &signature.details {
                            entry = entry.child(ui::caption(detail.clone(), p));
                        }
                        panel = panel.child(entry);
                    }
                }
                "Properties" => {
                    panel = panel
                        .child(ui::caption(
                            format!(
                                "PDF {} · {} pages",
                                self.info.pdf_version,
                                self.info.pages.len()
                            ),
                            p,
                        ))
                        .child(ui::caption(self.info.title.clone().unwrap_or_default(), p))
                        .child(ui::caption(self.info.author.clone().unwrap_or_default(), p));
                }
                _ => {
                    panel = panel.child(ui::caption("No items to display", p));
                }
            }
            main = main.child(panel);
        }
        let root = root.child(main.child(self.right_rail(p, cx)));
        if self.comments.has_summary() {
            root.child(self.comment_summary_panel(cx))
        } else if self.comments.has_properties() {
            root.child(self.comment_properties_panel(cx))
        } else if self.print_dialog.is_some() {
            root.child(self.print_panel(window, cx))
        } else if self.form_editor.has_data_export() {
            root.child(self.form_data_panel(cx))
        } else if self.form_editor.has_properties() {
            root.child(self.field_properties_panel(cx))
        } else if self.optimizer.is_some() {
            root.child(self.optimizer_panel(cx))
        } else if self.advanced_dialog.is_some() {
            root.child(self.advanced_panel(cx))
        } else {
            root
        }
    }
}

fn pdf_icon_button(
    id: impl Into<gpui::ElementId>,
    icon: &str,
    edge: f32,
    selected: bool,
    p: Palette,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .justify_center()
        .size(scaled(edge))
        .flex_shrink_0()
        .rounded(scaled(6.0))
        .cursor_pointer()
        .bg(if selected {
            p.accent.opacity(0.12)
        } else {
            p.surface.opacity(0.0)
        })
        .hover(move |v| v.bg(p.hover))
        .focus(move |v| v.border_1().border_color(p.accent))
        .child(ui::icon(
            icon.to_owned(),
            if selected { p.accent } else { p.muted },
            19.0,
        ))
}
fn pdf_tool_row(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    icon: &str,
    p: Palette,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .h(scaled(34.0))
        .min_w_0()
        .flex_shrink_0()
        .gap(scaled(10.0))
        .px(scaled(6.0))
        .rounded(scaled(6.0))
        .cursor_pointer()
        .text_size(scaled(13.5))
        .text_color(p.ink)
        .hover(move |v| v.bg(p.hover))
        .focus(move |v| v.border_1().border_color(p.accent))
        .child(ui::icon(icon.to_owned(), p.muted, 19.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(label.into()),
        )
}

fn flatten_outline(
    items: &[OutlineItem],
    depth: usize,
    out: &mut Vec<(usize, SharedString, Option<usize>)>,
) {
    if depth > 32 {
        return;
    }
    for item in items {
        if out.len() >= 2_000 {
            return;
        }
        out.push((depth, item.title.clone().into(), item.page));
        flatten_outline(&item.children, depth + 1, out);
    }
}

fn supported_tool(command: &str) -> bool {
    matches!(
        command,
        "form.prepare"
            | "form.import_data"
            | "form.export_data"
            | "form.merge_data"
            | "comment.import"
            | "comment.export"
            | "form.fields"
            | "form.detect"
            | "form.clear"
            | "form.flatten"
            | "form.field.properties"
            | "form.tab_order.row"
            | "form.tab_order.column"
            | "form.tab_order.structure"
            | "form.add.text"
            | "form.add.checkbox"
            | "form.add.radio"
            | "form.add.combo"
            | "form.add.list"
            | "form.add.button"
            | "form.add.image"
            | "form.add.date"
            | "form.add.signature"
            | "optimize.reduce"
            | "optimize.advanced"
            | "page.boxes"
            | "page.combine"
            | "page.crop"
            | "page.replace"
            | "page.split"
            | "protect.password"
            | "protect.remove"
            | "page.organize"
            | "page.rotate"
            | "page.delete"
            | "page.duplicate"
            | "page.insert"
            | "page.extract"
            | "export.image"
            | "export.text"
            | "export.docx"
            | "export.html"
            | "export.rtf"
            | "comment.highlight"
            | "comment.underline"
            | "comment.strikeout"
            | "comment.squiggly"
            | "comment.note"
            | "comment.ink"
            | "comment.line"
            | "comment.arrow"
            | "comment.square"
            | "comment.circle"
            | "comment.polyline"
            | "comment.polygon"
            | "comment.cloud"
            | "comment.eraser"
            | "comment.freetext"
            | "comment.flatten"
            | "comment.hide_all"
            | "comment.summarize"
            | "edit.text"
            | "edit.watermark"
            | "edit.header_footer"
            | "redact.mark"
            | "redact.pages"
            | "redact.search"
            | "redact.sanitize"
            | "ocr.recognize"
            | "sign.fill.text"
            | "sign.fill.signature"
            | "sign.fill.initials"
    )
}
