//! Original Reader comment threads, authoring and retained property drafts.
use super::*;
use crate::pdf::comments_backend::{PropsDraft, PropsTab};
use gpui::{AnyElement, App, Subscription};
use pdfcraft_engine::{NewAnnotation, NoteIcon, ReviewState, Shape};
use pdfcraft_render::Annotation;
use std::collections::BTreeMap;
#[path = "pdf_comment_actions_view.rs"]
mod actions_view;
#[path = "pdf_comment_canvas.rs"]
pub(super) mod canvas;
#[path = "pdf_comment_draw_view.rs"]
pub(super) mod draw_view;
#[path = "pdf_comment_filter_controls.rs"]
mod filter_controls;
#[path = "pdf_comment_filters.rs"]
mod filters;
use filters::{Category, Filters, SortBy, kind as comment_kind};
#[path = "pdf_comment_properties.rs"]
mod properties;

pub(super) struct Comments {
    pub(super) preferences: CommentPreferences,
    hidden: bool,
    gesture: Option<canvas::Gesture>,
    drawing: draw_view::Drawing,
    pointer_claimed: bool,
    summary: Option<actions_view::SummaryDialog>,
    summary_sort: pdfcraft_engine::SummarySort,
    add: Entity<TextInput>,
    reply: Entity<TextInput>,
    search: Entity<TextInput>,
    search_visible: bool,
    visible_count: usize,
    filters: Filters,
    filter_menu: bool,
    options_menu: bool,
    selected: Option<(usize, usize)>,
    menu: bool,
    status_menu: bool,
    editing: Option<Editing>,
    properties: Option<Properties>,
    dirty: bool,
    _subscriptions: Vec<Subscription>,
}
struct Editing {
    page: usize,
    index: usize,
    original: String,
    input: Entity<TextInput>,
    _subscription: Subscription,
}
struct Properties {
    draft: PropsDraft,
    inputs: BTreeMap<&'static str, Entity<TextInput>>,
    dirty: bool,
    error: Option<String>,
    focus: FocusHandle,
    pending_focus: bool,
    _subscriptions: Vec<Subscription>,
}
enum Completed {
    None,
    Add(String),
    Reply(String),
    Edit(String),
    Properties,
    Drawing,
    Delete(usize, usize),
}
impl Comments {
    pub(super) fn new(dark: bool, cx: &mut Context<PdfView>) -> Self {
        let input = |placeholder: &str, cx: &mut Context<PdfView>| {
            cx.new(|cx| {
                let mut input = TextInput::new("", dark, cx);
                input.set_placeholder(placeholder, cx);
                input
            })
        };
        let add = input("Add a comment", cx);
        let reply = input("Add a reply", cx);
        let search = input("Search comments", cx);
        let mut subscriptions = Vec::new();
        for field in [&add, &reply] {
            subscriptions.push(cx.subscribe(field, |this, _, _: &InputChanged, cx| {
                this.refresh_comment_dirty(cx)
            }));
        }
        subscriptions.push(cx.subscribe(&add, |this, _, _: &Submitted, cx| this.post_comment(cx)));
        subscriptions.push(cx.subscribe(&reply, |this, _, _: &Submitted, cx| {
            this.post_comment_reply(cx)
        }));
        subscriptions.push(cx.subscribe(&search, |this, _, _: &InputChanged, cx| {
            this.comments.visible_count = 100;
            cx.notify();
        }));
        Self {
            hidden: false,
            gesture: None,
            drawing: draw_view::Drawing::default(),
            pointer_claimed: false,
            summary: None,
            summary_sort: pdfcraft_engine::SummarySort::Page,
            preferences: CommentPreferences::default(),
            add,
            reply,
            search,
            search_visible: false,
            visible_count: 100,
            filters: Filters::default(),
            filter_menu: false,
            options_menu: false,
            selected: None,
            menu: false,
            status_menu: false,
            editing: None,
            properties: None,
            dirty: false,
            _subscriptions: subscriptions,
        }
    }
    pub(super) fn dragging(&self) -> bool {
        self.gesture.is_some() || self.drawing.dragging()
    }
    pub(super) fn cancel_gesture(&mut self) {
        self.gesture = None;
        self.drawing.cancel();
    }
    pub(super) fn inspect_selection(&self) -> serde_json::Value {
        serde_json::json!({"selected":self.selected,"dragging":self.dragging(),"pointer_claimed":self.pointer_claimed,"draw_tool":self.drawing.tool.map(|tool|tool.command()),"drawing_pending":self.drawing.pending(),"drawing":self.drawing.inspect()})
    }
    pub(super) fn dirty(&self) -> bool {
        self.dirty
    }
    pub(super) fn reconcile_selection(&mut self, old: &DocInfo, new: &DocInfo) {
        let Some((page, index)) = self.selected else {
            return;
        };
        let previous = old
            .annotations
            .iter()
            .find(|a| a.page == page && a.index == index);
        self.selected = previous.and_then(|previous| {
            new.annotations
                .iter()
                .find(|a| {
                    a.in_reply_to.is_none()
                        && match &previous.name {
                            Some(name) => a.name.as_ref() == Some(name),
                            None => {
                                a.page == page
                                    && a.index == index
                                    && a.contents == previous.contents
                                    && a.subtype == previous.subtype
                            }
                        }
                })
                .map(|a| (a.page, a.index))
        });
    }
    pub(super) fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
        if hidden {
            self.cancel_gesture();
        }
    }
    pub(super) fn hidden(&self) -> bool {
        self.hidden
    }
    pub(super) fn has_summary(&self) -> bool {
        self.summary.is_some()
    }
    pub(super) fn has_draft(&self) -> bool {
        self.dirty
            || self.editing.is_some()
            || self.properties.is_some()
            || self.summary.is_some()
            || self.gesture.is_some()
            || self.drawing.pending()
    }
    pub(super) fn has_properties(&self) -> bool {
        self.properties.is_some()
    }
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<PdfView>) {
        self.drawing.set_dark(dark, cx);
        for input in [&self.add, &self.reply, &self.search] {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some(edit) = &self.editing {
            edit.input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some(props) = &self.properties {
            for input in props.inputs.values() {
                input.update(cx, |input, cx| input.set_dark(dark, cx));
            }
        }
    }
    pub(super) fn focus_if_needed(&mut self, window: &mut Window) {
        self.drawing.focus_if_needed(window);
        if let Some(summary) = &mut self.summary {
            summary.focus_if_needed(window);
        }
        if let Some(props) = &mut self.properties {
            if props.pending_focus {
                window.focus(&props.focus);
                props.pending_focus = false;
            }
        }
    }
}
impl Properties {
    fn new(draft: PropsDraft, dark: bool, cx: &mut Context<PdfView>) -> Self {
        let mut inputs = BTreeMap::new();
        let mut subscriptions = Vec::new();
        for (key, text) in [
            ("author", draft.edited.author.clone()),
            ("subject", draft.edited.subject.clone()),
            ("opacity", (draft.edited.opacity * 100.).to_string()),
            ("width", draft.edited.width.unwrap_or(1.).to_string()),
        ] {
            let input = cx.new(|cx| TextInput::new(&text, dark, cx));
            subscriptions.push(cx.subscribe(&input, |this, _, _: &InputChanged, cx| {
                if let Some(props) = &mut this.comments.properties {
                    props.dirty = true;
                    props.error = None;
                }
                this.refresh_comment_dirty(cx);
            }));
            inputs.insert(key, input);
        }
        Self {
            draft,
            inputs,
            dirty: false,
            error: None,
            focus: cx.focus_handle(),
            pending_focus: true,
            _subscriptions: subscriptions,
        }
    }
    fn values(&self, cx: &App) -> Result<PropsDraft, String> {
        let mut draft = self.draft.clone();
        let text = |key: &str| {
            self.inputs
                .get(key)
                .map(|input| input.read(cx).text())
                .unwrap_or("")
        };
        draft.edited.author = text("author").into();
        draft.edited.subject = text("subject").into();
        if draft.edited.restylable {
            draft.edited.opacity = text("opacity")
                .trim()
                .parse::<f64>()
                .map_err(|_| "Enter opacity from 0 to 100 percent")?
                / 100.;
            if draft.edited.width.is_some() {
                draft.edited.width = Some(
                    text("width")
                        .trim()
                        .parse::<f64>()
                        .map_err(|_| "Enter line thickness in points")?,
                );
            }
        }
        Ok(draft)
    }
}

impl PdfView {
    fn refresh_comment_dirty(&mut self, cx: &mut Context<Self>) {
        self.comments.dirty = !self.comments.add.read(cx).text().trim().is_empty()
            || !self.comments.reply.read(cx).text().trim().is_empty()
            || self
                .comments
                .editing
                .as_ref()
                .is_some_and(|edit| edit.input.read(cx).text() != edit.original)
            || self.comments.properties.as_ref().is_some_and(|props| {
                props
                    .values(cx)
                    .map(|draft| !crate::pdf::comments_backend::edits(&draft).is_empty())
                    .unwrap_or(true)
            });
        cx.emit(Changed);
        cx.notify();
    }
    fn select_comment(&mut self, page: usize, index: usize, cx: &mut Context<Self>) {
        if self.comments.selected == Some((page, index)) {
            return;
        }
        if !self.comments.reply.read(cx).text().trim().is_empty() || self.comments.editing.is_some()
        {
            self.notice = Some(
                "Post or cancel the current reply or edit before selecting another comment.".into(),
            );
            cx.notify();
            return;
        }
        self.comments.selected = Some((page, index));
        self.comments.menu = false;
        self.comments.status_menu = false;
        self.comments
            .reply
            .update(cx, |input, _| input.clear_history());
        self.go_to(page, cx);
    }
    fn post_comment(&mut self, cx: &mut Context<Self>) {
        let text = self.comments.add.read(cx).text().to_owned();
        if text.trim().is_empty() {
            return;
        }
        let Some(page) = self.info.pages.get(self.page) else {
            return;
        };
        let at = page.view_to_user(page.width - 44., 24.).map(f64::from);
        let shape = Shape::Note {
            at,
            icon: NoteIcon::Comment,
        };
        let style = self.comments.preferences.style_for_shape(&shape);
        let edit = Edit::AddAnnotation(NewAnnotation {
            page: self.page,
            shape,
            style,
            contents: text.trim().into(),
            author: self.comments.preferences.author.clone(),
        });
        self.comment_operation(move |doc| doc.apply(edit), Completed::Add(text), cx);
    }
    fn make_comment_default(&mut self, page: usize, index: usize, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(tool) = self
            .info
            .annotations
            .iter()
            .find(|a| a.page == page && a.index == index)
            .and_then(crate::pdf::comment_preferences::tool_for)
        else {
            return;
        };
        self.busy = true;
        let session = self.session.clone();
        let task = cx.background_executor().spawn(async move {
            session
                .lock()
                .map_err(|_| "Could not access PDF".to_owned())?
                .comment_properties(page, index)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(draft) => {
                        let props = draft.original;
                        this.comments.preferences.adopt_properties(
                            tool,
                            props.color,
                            props.opacity,
                            props.width,
                        );
                        this.comments.menu = false;
                        this.notice = Some(format!(
                            "New {} comments will look like this one",
                            tool.label()
                        ));
                        cx.emit(CommentPreferencesChanged(this.comments.preferences.clone()));
                    }
                    Err(error) => this.notice = Some(error),
                }
                if this.pending {
                    this.pending = false;
                    this.load_page(cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn post_comment_reply(&mut self, cx: &mut Context<Self>) {
        let Some((page, index)) = self.comments.selected else {
            return;
        };
        let text = self.comments.reply.read(cx).text().to_owned();
        if text.trim().is_empty() {
            return;
        }
        let edit = Edit::ReplyToAnnotation {
            page,
            index,
            text: text.trim().into(),
            author: self.comments.preferences.author.clone(),
        };
        self.comment_operation(move |doc| doc.apply(edit), Completed::Reply(text), cx);
    }
    fn edit_comment(
        &mut self,
        page: usize,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy || self.comments.editing.is_some() {
            return;
        }
        let Some(annotation) = self
            .info
            .annotations
            .iter()
            .find(|a| a.page == page && a.index == index)
        else {
            return;
        };
        if annotation.locked {
            self.notice = Some("Unlock this comment to edit its text.".into());
            cx.notify();
            return;
        }
        let original = annotation.contents.clone().unwrap_or_default();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(&original, self.dark, cx);
            input.set_multiline(true, cx);
            input
        });
        let subscription = cx.subscribe(&input, |this, _, _: &InputChanged, cx| {
            this.refresh_comment_dirty(cx)
        });
        window.focus(&input.read(cx).focus_handle(cx));
        self.comments.editing = Some(Editing {
            page,
            index,
            original,
            input,
            _subscription: subscription,
        });
        self.comments.menu = false;
        cx.notify();
    }
    fn save_comment_edit(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = &self.comments.editing else {
            return;
        };
        let text = edit.input.read(cx).text().to_owned();
        let command = Edit::SetAnnotationContents {
            page: edit.page,
            index: edit.index,
            text: text.clone(),
        };
        self.comment_operation(move |doc| doc.apply(command), Completed::Edit(text), cx);
    }
    fn open_comment_properties(&mut self, page: usize, index: usize, cx: &mut Context<Self>) {
        if self.busy || self.comments.properties.is_some() {
            return;
        }
        self.busy = true;
        self.comments.menu = false;
        let session = self.session.clone();
        let task = cx.background_executor().spawn(async move {
            session
                .lock()
                .map_err(|_| "Could not access PDF".to_owned())?
                .comment_properties(page, index)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(draft) => {
                        this.comments.properties = Some(Properties::new(draft, this.dark, cx))
                    }
                    Err(error) => this.notice = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn apply_comment_properties(&mut self, cx: &mut Context<Self>) {
        let Some(props) = &self.comments.properties else {
            return;
        };
        let draft = match props.values(cx) {
            Ok(draft) => draft,
            Err(error) => {
                if let Some(props) = &mut self.comments.properties {
                    props.error = Some(error);
                }
                cx.notify();
                return;
            }
        };
        self.comment_operation(
            move |doc| doc.apply_comment_properties(&draft),
            Completed::Properties,
            cx,
        );
    }
    fn comment_operation(
        &mut self,
        operation: impl FnOnce(&mut PdfDocument) -> Result<(), String> + Send + 'static,
        completed: Completed,
        cx: &mut Context<Self>,
    ) {
        if self.busy || !self.editable {
            return;
        }
        if matches!(completed, Completed::Delete(..)) && self.comments.has_draft() {
            self.notice =
                Some("Post or cancel the current comment draft before deleting a thread.".into());
            cx.notify();
            return;
        }
        self.busy = true;
        self.mutation = true;
        self.notice = None;
        cx.emit(Changed);
        cx.notify();
        let before = self
            .info
            .annotations
            .iter()
            .filter_map(|a| a.name.clone())
            .collect::<Vec<_>>();
        let session = self.session.clone();
        let task = cx.background_executor().spawn(async move {
            let mut doc = session
                .lock()
                .map_err(|_| "Could not access PDF".to_owned())?;
            let result = operation(&mut doc);
            Ok::<_, String>((Snapshot::read(&doc), result))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                this.mutation = false;
                this.pending = false;
                let result = match result {
                    Ok((snapshot, result)) => {
                        this.apply_snapshot(snapshot);
                        result
                    }
                    Err(error) => Err(error),
                };
                match result {
                    Ok(()) => {
                        match completed {
                            Completed::Add(text) => {
                                if this.comments.add.read(cx).text() == text {
                                    this.comments
                                        .add
                                        .update(cx, |input, cx| input.set_text("", cx));
                                }
                                this.comments.selected = this
                                    .info
                                    .annotations
                                    .iter()
                                    .find(|a| {
                                        a.in_reply_to.is_none()
                                            && a.name
                                                .as_ref()
                                                .is_some_and(|name| !before.contains(name))
                                    })
                                    .map(|a| (a.page, a.index));
                            }
                            Completed::Reply(text) => {
                                if this.comments.reply.read(cx).text() == text {
                                    this.comments
                                        .reply
                                        .update(cx, |input, cx| input.set_text("", cx));
                                }
                            }
                            Completed::Edit(text) => {
                                if this
                                    .comments
                                    .editing
                                    .as_ref()
                                    .is_some_and(|edit| edit.input.read(cx).text() == text)
                                {
                                    this.comments.editing = None;
                                } else if let Some(edit) = &mut this.comments.editing {
                                    edit.original = text;
                                }
                            }
                            Completed::Properties => this.comments.properties = None,
                            Completed::Drawing => {
                                this.comments
                                    .drawing
                                    .complete(this.comments.preferences.pinned);
                                this.comments.selected = this
                                    .info
                                    .annotations
                                    .iter()
                                    .find(|a| {
                                        a.in_reply_to.is_none()
                                            && a.name
                                                .as_ref()
                                                .is_some_and(|name| !before.contains(name))
                                    })
                                    .map(|a| (a.page, a.index));
                            }
                            Completed::Delete(page, index) => {
                                if this.comments.selected == Some((page, index)) {
                                    this.comments.selected = None;
                                }
                            }
                            Completed::None => {}
                        }
                        this.comments.menu = false;
                        this.comments.status_menu = false;
                        this.advanced_focus = true;
                    }
                    Err(error) => {
                        if let Some(props) = &mut this.comments.properties {
                            props.error = Some(error)
                        } else {
                            this.notice = Some(error)
                        }
                    }
                }
                this.refresh_comment_dirty(cx);
                this.load_page(cx);
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn comments_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let state = &self.comments;
        let count = self
            .info
            .annotations
            .iter()
            .filter(|a| a.state.is_none())
            .count();
        let mut panel = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(scaled(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(ui::caption(format!("{count} comments"), p))
                    .child(
                        pdf_icon_button("comments-more", "ellipsis", 26., state.options_menu, p)
                            .tooltip(move |_, cx| ui::tooltip("More options", p, cx))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.comments.options_menu = !this.comments.options_menu;
                                this.comments.filter_menu = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        pdf_icon_button(
                            "comments-filter",
                            "filter",
                            26.,
                            state.filters.active() || state.filter_menu,
                            p,
                        )
                        .tooltip(move |_, cx| ui::tooltip("Filter comments", p, cx))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.comments.filter_menu = !this.comments.filter_menu;
                            this.comments.options_menu = false;
                            cx.notify();
                        })),
                    )
                    .child(
                        pdf_icon_button("comments-search", "search", 26., state.search_visible, p)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.comments.search_visible = !this.comments.search_visible;
                                if this.comments.search_visible {
                                    window.focus(&this.comments.search.read(cx).focus_handle(cx));
                                }
                                cx.notify();
                            })),
                    ),
            );
        if state.options_menu || state.filter_menu {
            panel = panel.child(self.comment_filter_controls(cx));
        }
        if state.search_visible {
            panel = panel.child(state.search.clone());
        }
        if self.editable {
            panel = panel.child(state.add.clone());
            if !state.add.read(cx).text().trim().is_empty() {
                panel = panel.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(scaled(4.))
                        .child(
                            ui::button("comments-post", "Post", p, ButtonVariant::Primary)
                                .on_click(cx.listener(|this, _, _, cx| this.post_comment(cx))),
                        )
                        .child(
                            ui::button("comments-cancel-new", "Cancel", p, ButtonVariant::Ghost)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.comments
                                        .add
                                        .update(cx, |input, cx| input.set_text("", cx));
                                    this.refresh_comment_dirty(cx);
                                })),
                        ),
                )
            }
        }
        let query = if state.search_visible {
            state.search.read(cx).text().trim().to_lowercase()
        } else {
            String::new()
        };
        let mut replies_by_name: BTreeMap<&str, Vec<&Annotation>> = BTreeMap::new();
        for annotation in &self.info.annotations {
            if let Some(parent) = annotation.in_reply_to.as_deref() {
                replies_by_name.entry(parent).or_default().push(annotation);
            }
        }
        let mut previous = None;
        let mut shown = 0;
        for annotation in state.filters.roots(&self.info.annotations, &query) {
            let thread = annotation
                .name
                .as_deref()
                .and_then(|name| replies_by_name.get(name))
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            shown += 1;
            if shown > state.visible_count {
                continue;
            }
            let group = match state.filters.sort {
                SortBy::Page => Some(format!(
                    "Page {}",
                    self.info
                        .pages
                        .get(annotation.page)
                        .map(|page| page.label.clone())
                        .unwrap_or_else(|| (annotation.page + 1).to_string())
                )),
                SortBy::Author => Some(
                    annotation
                        .author
                        .clone()
                        .filter(|name| !name.is_empty())
                        .unwrap_or_else(|| "Unknown author".into()),
                ),
                SortBy::Date => None,
                SortBy::Type => Some(comment_kind(annotation).into()),
                SortBy::Color => Some(if annotation.color.is_some() {
                    format!("#{}", filters::color_key(annotation))
                } else {
                    "No colour".into()
                }),
            };
            if group.is_some() && group != previous {
                panel = panel.child(ui::caption(group.clone().unwrap_or_default(), p));
                previous = group;
            }
            panel = panel.child(self.comment_card(annotation, thread, cx));
        }
        if shown == 0 {
            panel = panel.child(ui::caption(
                if query.is_empty() && !state.filters.active() {
                    "No comments yet. Pick a tool in the quick bar, or type above."
                } else {
                    "No comments match."
                },
                p,
            ));
        }
        if shown > state.visible_count {
            panel = panel.child(
                ui::button(
                    "comments-show-more",
                    format!("Show more ({} remaining)", shown - state.visible_count),
                    p,
                    ButtonVariant::Secondary,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.comments.visible_count = this.comments.visible_count.saturating_add(100);
                    cx.notify();
                })),
            );
        }
        panel.into_any_element()
    }
    fn comment_card(
        &self,
        annotation: &Annotation,
        thread: &[&Annotation],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette();
        let (page, index) = (annotation.page, annotation.index);
        let selected = self.comments.selected == Some((page, index));
        let marked = thread
            .iter()
            .rev()
            .find(|r| r.is_mark())
            .is_some_and(|r| r.state.as_deref() == Some("Marked"));
        let status = thread
            .iter()
            .rev()
            .filter(|r| !r.is_mark())
            .find_map(|r| r.state.as_deref());
        let color: gpui::Hsla = annotation
            .color
            .map(|color| {
                let luma = 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
                let color = if !self.dark && luma > 150. / 255. {
                    color.map(|c| c * 0.55)
                } else {
                    color
                };
                gpui::rgb(
                    ((color[0].clamp(0., 1.) * 255.) as u32) << 16
                        | ((color[1].clamp(0., 1.) * 255.) as u32) << 8
                        | (color[2].clamp(0., 1.) * 255.) as u32,
                )
                .into()
            })
            .unwrap_or(p.accent);
        let mut header = div()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .gap(scaled(5.))
            .child(
                div()
                    .id(SharedString::from(format!("comment-card-{page}-{index}")))
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .gap(scaled(6.))
                    .cursor_pointer()
                    .child(
                        div()
                            .size(scaled(26.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .size(scaled(24.))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(gpui::rgb(if self.dark { 0x555555 } else { 0xd8d8d8 }))
                                    .child(ui::icon(comment_icon(&annotation.subtype), color, 13.)),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(scaled(12.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(
                                annotation
                                    .author
                                    .clone()
                                    .filter(|s| !s.is_empty())
                                    .unwrap_or_else(|| "Unknown author".into()),
                            ),
                    )
                    .on_click(
                        cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                            this.select_comment(page, index, cx);
                            if event.click_count() == 2 && this.editable {
                                this.edit_comment(page, index, window, cx);
                            }
                        }),
                    ),
            );
        if annotation.locked {
            header = header.child(ui::icon("lock", p.muted, 13.));
        }
        if selected && self.editable {
            header = header
                .child(
                    pdf_icon_button("comment-mark", "circle-check", 22., marked, p).on_click(
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            let edit = Edit::MarkAnnotation {
                                page,
                                index,
                                marked: !marked,
                                author: this.comments.preferences.author.clone(),
                            };
                            this.comment_operation(move |doc| doc.apply(edit), Completed::None, cx);
                        }),
                    ),
                )
                .child(
                    pdf_icon_button("comment-more", "ellipsis", 22., self.comments.menu, p)
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.comments.menu = !this.comments.menu;
                            cx.notify();
                        })),
                );
        } else if marked {
            header = header.child(ui::icon("circle-check", p.accent, 14.));
        }
        let mut card = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(scaled(6.))
            .pl(scaled(10.))
            .pr(scaled(8.))
            .py(scaled(10.))
            .border_l(scaled(if selected { 4. } else { 0. }))
            .border_color(p.accent)
            .border_b_1()
            .rounded(scaled(6.))
            .bg(if selected { p.hover } else { p.surface })
            .child(header);
        if let Some(date) = &annotation.modified {
            card = card.child(
                div()
                    .pl(scaled(34.))
                    .child(ui::caption(pdfcraft_render::pretty_date(date), p)),
            );
        }
        let editing = self
            .comments
            .editing
            .as_ref()
            .filter(|edit| edit.page == page && edit.index == index);
        if let Some(edit) = editing {
            card = card
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .min_w_0()
                        .h(scaled(56.))
                        .pl(scaled(34.))
                        .flex_shrink_0()
                        .child(edit.input.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(scaled(4.))
                        .child(
                            ui::button("comment-edit-save", "Save", p, ButtonVariant::Primary)
                                .on_click(cx.listener(|this, _, _, cx| this.save_comment_edit(cx))),
                        )
                        .child(
                            ui::button("comment-edit-cancel", "Cancel", p, ButtonVariant::Ghost)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if !this.busy {
                                        this.comments.editing = None;
                                        window.focus(&this.focus);
                                        this.refresh_comment_dirty(cx);
                                    }
                                })),
                        ),
                )
        } else {
            card = card.child(
                div()
                    .text_size(scaled(13.))
                    .min_w_0()
                    .pl(scaled(34.))
                    .child(
                        annotation
                            .contents
                            .clone()
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| comment_kind(annotation).into()),
                    ),
            );
        }
        if let Some(status) = status.filter(|s| *s != "None") {
            card = card.child(div().pl(scaled(34.)).child(ui::badge(status.to_owned(), p)));
        }
        for reply in thread.iter().filter(|r| r.state.is_none()) {
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .min_w_0()
                    .gap(scaled(3.))
                    .pl(scaled(10.))
                    .border_l_1()
                    .border_color(p.line)
                    .child(
                        div()
                            .text_size(scaled(12.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(reply.author.clone().unwrap_or_else(|| "Reply".into())),
                    )
                    .child(
                        div()
                            .text_size(scaled(12.5))
                            .child(reply.contents.clone().unwrap_or_default()),
                    ),
            );
        }
        if selected && self.editable {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .min_w_0()
                    .pl(scaled(34.))
                    .gap(scaled(4.))
                    .child(div().flex_1().min_w_0().child(self.comments.reply.clone()))
                    .child(
                        ui::button("comment-reply-post", "Post", p, ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, cx| this.post_comment_reply(cx))),
                    ),
            );
            if !self.comments.reply.read(cx).text().trim().is_empty() {
                card = card.child(
                    ui::button(
                        "comment-reply-cancel",
                        "Cancel reply",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.comments
                            .reply
                            .update(cx, |input, cx| input.set_text("", cx));
                        this.refresh_comment_dirty(cx);
                    })),
                );
            }
            if self.comments.menu {
                let mut menu = div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .min_w_0()
                    .gap(scaled(3.))
                    .p(scaled(5.))
                    .border_1()
                    .border_color(p.line)
                    .bg(p.surface);
                if !annotation.locked {
                    menu = menu.child(
                        ui::button("comment-menu-edit", "Edit", p, ButtonVariant::Ghost)
                            .justify_start()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.edit_comment(page, index, window, cx)
                            })),
                    );
                }
                menu = menu.child(
                    ui::button("comment-menu-status", "Set status", p, ButtonVariant::Ghost)
                        .justify_start()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.comments.status_menu = !this.comments.status_menu;
                            cx.notify();
                        })),
                );
                if self.comments.status_menu {
                    for state in [
                        ReviewState::None,
                        ReviewState::Accepted,
                        ReviewState::Cancelled,
                        ReviewState::Completed,
                        ReviewState::Rejected,
                    ] {
                        menu = menu.child(
                            ui::button(
                                SharedString::from(format!("comment-status-{}", state.name())),
                                state.name(),
                                p,
                                ButtonVariant::Ghost,
                            )
                            .justify_start()
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    let edit = Edit::SetAnnotationStatus {
                                        page,
                                        index,
                                        state,
                                        author: this.comments.preferences.author.clone(),
                                    };
                                    this.comment_operation(
                                        move |doc| doc.apply(edit),
                                        Completed::None,
                                        cx,
                                    );
                                },
                            )),
                        );
                    }
                }
                let text = annotation.contents.clone().unwrap_or_default();
                menu = menu
                    .child(
                        ui::button("comment-copy", "Copy text", p, ButtonVariant::Ghost)
                            .justify_start()
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))
                            }),
                    )
                    .child(
                        ui::button("comment-properties", "Properties…", p, ButtonVariant::Ghost)
                            .justify_start()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_comment_properties(page, index, cx)
                            })),
                    );
                if crate::pdf::comment_preferences::tool_for(annotation).is_some() {
                    menu = menu.child(
                        ui::button("comment-make-default", "", p, ButtonVariant::Ghost)
                            .w_full()
                            .min_w_0()
                            .h_auto()
                            .min_h(scaled(30.))
                            .py(scaled(5.))
                            .whitespace_normal()
                            .justify_start()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .child("Make Current Properties Default"),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.make_comment_default(page, index, cx)
                            })),
                    );
                }
                if !annotation.locked {
                    menu = menu.child(
                        ui::button("comment-delete", "Delete", p, ButtonVariant::Ghost)
                            .justify_start()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.comment_operation(
                                    move |doc| doc.apply(Edit::DeleteAnnotation { page, index }),
                                    Completed::Delete(page, index),
                                    cx,
                                )
                            })),
                    );
                }
                card = card.child(menu);
            }
        }
        card.into_any_element()
    }
}
fn comment_icon(subtype: &str) -> &'static str {
    match subtype {
        "Highlight" => "highlighter",
        "Underline" => "underline",
        "StrikeOut" => "strikethrough",
        "Squiggly" => "spline",
        "FreeText" => "type",
        "Ink" => "pencil",
        "Square" => "square",
        "Circle" => "circle",
        "Line" => "move-right",
        "Polygon" | "PolyLine" => "pen-tool",
        "Caret" => "text-select",
        "Redact" => "rectangle-horizontal",
        "Stamp" => "stamp",
        "FileAttachment" => "paperclip",
        _ => "message-square-text",
    }
}
