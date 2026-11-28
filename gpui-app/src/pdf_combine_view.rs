//! Combine Files source table. The source PDFs remain separate retained sessions.
use super::*;
use crate::pdf::CombineSource;
use gpui::{
    AnyElement, App, ExternalPaths, FontWeight, ListAlignment, ListState, PathPromptOptions,
    Subscription, list,
};
use std::collections::{BTreeSet, HashMap};

actions!(pdf_combine, [CombineUndo, CombineRedo]);
#[derive(Clone)]
struct Row {
    id: u64,
    source: Arc<CombineSource>,
    range: String,
}
pub struct CombineView {
    dark: bool,
    focus: FocusHandle,
    rows: Vec<Row>,
    selected: BTreeSet<u64>,
    anchor: Option<usize>,
    next_id: u64,
    inputs: HashMap<u64, Entity<TextInput>>,
    passwords: HashMap<u64, Entity<TextInput>>,
    subscriptions: Vec<Subscription>,
    undo: Vec<Vec<Row>>,
    redo: Vec<Vec<Row>>,
    list: ListState,
    busy: bool,
    notice: Option<String>,
    sort: Option<(&'static str, bool)>,
    name: Entity<TextInput>,
}
impl EventEmitter<Created> for CombineView {}
impl EventEmitter<Changed> for CombineView {}
impl CombineView {
    pub fn new(dark: bool, cx: &mut Context<Self>) -> Self {
        cx.bind_keys([
            KeyBinding::new(
                "cmd-z",
                CombineUndo,
                Some("PdfCombine && !PolymathTextInput"),
            ),
            KeyBinding::new(
                "cmd-shift-z",
                CombineRedo,
                Some("PdfCombine && !PolymathTextInput"),
            ),
        ]);
        Self {
            dark,
            focus: cx.focus_handle(),
            rows: Vec::new(),
            selected: BTreeSet::new(),
            anchor: None,
            next_id: 1,
            inputs: HashMap::new(),
            passwords: HashMap::new(),
            subscriptions: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            list: ListState::new(0, ListAlignment::Top, px(300.)),
            busy: false,
            notice: None,
            sort: None,
            name: cx.new(|cx| TextInput::new("Combined.pdf", dark, cx)),
        }
    }
    pub fn busy(&self) -> bool {
        self.busy
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        for input in self
            .inputs
            .values()
            .chain(self.passwords.values())
            .chain(std::iter::once(&self.name))
        {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        cx.notify();
    }
    fn remember(&mut self) {
        self.undo.push(self.rows.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    fn trim_history(&mut self) {
        // Snapshots share input bytes. Bound the distinct retained bytes too,
        // so repeated add/remove operations cannot accumulate large PDFs.
        let mut seen = std::collections::HashSet::new();
        let mut used = 0u64;
        for row in &self.rows {
            if seen.insert(Arc::as_ptr(&row.source.bytes)) {
                used = used.saturating_add(row.source.bytes.len() as u64);
            }
        }
        let mut discard = 0;
        for (index, snapshot) in self.undo.iter().enumerate().rev() {
            for row in snapshot {
                if seen.insert(Arc::as_ptr(&row.source.bytes)) {
                    used = used.saturating_add(row.source.bytes.len() as u64);
                }
            }
            if used > crate::pdf::MAX_PDF_BYTES * 4 {
                discard = index + 1;
                break;
            }
        }
        self.undo.drain(..discard);
    }
    fn bind_inputs(&mut self, cx: &mut Context<Self>) {
        self.trim_history();
        self.inputs.clear();
        self.passwords.clear();
        self.subscriptions.clear();
        for row in &self.rows {
            let id = row.id;
            let input = cx.new(|cx| TextInput::new(&row.range, self.dark, cx));
            self.subscriptions.push(cx.subscribe(
                &input,
                move |this, input, _: &InputChanged, cx| {
                    let text = input.read(cx).text().to_owned();
                    if this
                        .rows
                        .iter()
                        .find(|row| row.id == id)
                        .is_some_and(|row| row.range != text)
                    {
                        this.remember();
                        if let Some(row) = this.rows.iter_mut().find(|row| row.id == id) {
                            row.range = text;
                        }
                        cx.notify();
                    }
                },
            ));
            self.inputs.insert(id, input);
            let password = cx.new(|cx| {
                let mut input = TextInput::new("", self.dark, cx);
                input.set_masked(true, cx);
                input
            });
            self.subscriptions
                .push(cx.subscribe(&password, move |this, _, _: &Submitted, cx| {
                    this.unlock(id, cx)
                }));
            self.passwords.insert(id, password);
        }
        self.list.reset(self.rows.len());
    }
    fn undo(&mut self, redo: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let next = if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        if let Some(next) = next {
            if redo {
                self.undo.push(self.rows.clone());
            } else {
                self.redo.push(self.rows.clone());
            }
            self.rows = next;
            self.selected
                .retain(|id| self.rows.iter().any(|row| row.id == *id));
            self.bind_inputs(cx);
            cx.notify();
        }
    }
    pub fn add_files(&mut self, cx: &mut Context<Self>) {
        self.pick(false, cx);
    }
    fn pick(&mut self, folders: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: !folders,
            directories: folders,
            multiple: true,
            prompt: Some(
                if folders {
                    "Add folder and subfolders"
                } else {
                    "Add files to combine"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await {
                let _ = this.update(cx, |this, cx| this.add_paths(paths, cx));
            }
        })
        .detach();
    }
    pub fn add_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.notice = None;
        cx.emit(Changed);
        cx.notify();
        let remaining = 1000usize.saturating_sub(self.rows.len());
        let budget = crate::pdf::MAX_PDF_BYTES.saturating_mul(2).saturating_sub(
            self.rows
                .iter()
                .map(|row| row.source.bytes.len() as u64)
                .sum(),
        );
        let task = cx.background_executor().spawn(async move {
            let mut files = Vec::new();
            let mut errors = Vec::new();
            let mut pending: Vec<_> = paths.into_iter().rev().map(|path| (path, 0usize)).collect();
            while let Some((path, depth)) = pending.pop() {
                if files.len() >= remaining {
                    errors.push("At most 1,000 files can be added to one combine list".into());
                    break;
                }
                match std::fs::symlink_metadata(&path) {
                    Ok(metadata) if metadata.is_dir() => {
                        if depth >= 16 {
                            errors.push(format!(
                                "{}: folder nesting exceeds 16 levels",
                                path.display()
                            ));
                            continue;
                        }
                        match std::fs::read_dir(&path) {
                            Ok(entries) => {
                                let mut children: Vec<_> = entries
                                    .filter_map(Result::ok)
                                    .map(|entry| entry.path())
                                    .collect();
                                children.sort();
                                pending.extend(
                                    children.into_iter().rev().map(|path| (path, depth + 1)),
                                );
                            }
                            Err(error) => errors.push(format!("{}: {error}", path.display())),
                        }
                    }
                    Ok(metadata) if metadata.is_file() => files.push(path),
                    Ok(_) => {}
                    Err(error) => errors.push(format!("{}: {error}", path.display())),
                }
            }
            let mut sources = Vec::new();
            let mut used = 0u64;
            for path in files {
                match CombineSource::load(&path) {
                    Ok(source) => {
                        used = used.saturating_add(source.bytes.len() as u64);
                        if used > budget {
                            errors
                                .push("The combine list exceeds the 256 MB operation limit".into());
                            break;
                        }
                        sources.push(Arc::new(source));
                    }
                    Err(error) => errors.push(error),
                }
            }
            (sources, errors)
        });
        cx.spawn(async move |this, cx| {
            let (sources, errors) = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                if !sources.is_empty() {
                    this.remember();
                    for source in sources {
                        let id = this.next_id;
                        this.next_id += 1;
                        this.rows.push(Row {
                            id,
                            source,
                            range: String::new(),
                        });
                    }
                    this.bind_inputs(cx);
                }
                if !errors.is_empty() {
                    this.notice = Some(errors.into_iter().take(8).collect::<Vec<_>>().join("\n"));
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    fn unlock(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(row) = self.rows.iter().find(|row| row.id == id) else {
            return;
        };
        let Some(input) = self.passwords.get(&id) else {
            return;
        };
        let password = input.read(cx).text().to_owned();
        let source = row.source.clone();
        self.busy = true;
        cx.emit(Changed);
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async move { source.unlock(password) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(source) => {
                        this.remember();
                        if let Some(row) = this.rows.iter_mut().find(|row| row.id == id) {
                            row.source = Arc::new(source);
                        }
                        this.bind_inputs(cx);
                        this.notice = None;
                    }
                    Err(error) => this.notice = Some(error),
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    fn move_selected(&mut self, down: bool, cx: &mut Context<Self>) {
        if self.busy || self.selected.is_empty() {
            return;
        }
        self.remember();
        if down {
            for i in (0..self.rows.len().saturating_sub(1)).rev() {
                if self.selected.contains(&self.rows[i].id)
                    && !self.selected.contains(&self.rows[i + 1].id)
                {
                    self.rows.swap(i, i + 1);
                }
            }
        } else {
            for i in 1..self.rows.len() {
                if self.selected.contains(&self.rows[i].id)
                    && !self.selected.contains(&self.rows[i - 1].id)
                {
                    self.rows.swap(i, i - 1);
                }
            }
        }
        self.list.reset(self.rows.len());
        cx.notify();
    }
    fn remove(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.selected.is_empty() {
            return;
        }
        self.remember();
        self.rows.retain(|row| !self.selected.contains(&row.id));
        self.selected.clear();
        self.bind_inputs(cx);
        cx.notify();
    }
    fn sort_by(&mut self, key: &'static str, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.remember();
        let descending = self
            .sort
            .is_some_and(|(last, descending)| last == key && !descending);
        self.rows.sort_by(|a, b| {
            let order = match key {
                "pages" => a.source.pages.cmp(&b.source.pages),
                "size" => a.source.original_size.cmp(&b.source.original_size),
                "modified" => a.source.modified.cmp(&b.source.modified),
                "warnings" => a.source.problem.cmp(&b.source.problem),
                _ => a
                    .source
                    .name
                    .to_lowercase()
                    .cmp(&b.source.name.to_lowercase()),
            };
            if descending { order.reverse() } else { order }
        });
        self.sort = Some((key, descending));
        self.list.reset(self.rows.len());
        cx.notify();
    }
    fn combine(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let name = self.name.read(cx).text().trim().to_owned();
        if name.is_empty() {
            self.notice = Some("Enter a name for the combined PDF".into());
            cx.notify();
            return;
        }
        let sources = self
            .rows
            .iter()
            .map(|row| (row.source.clone(), row.range.clone()))
            .collect::<Vec<_>>();
        self.busy = true;
        self.notice = None;
        cx.emit(Changed);
        cx.notify();
        let output_name = name.clone();
        let task = cx
            .background_executor()
            .spawn(async move { PdfDocument::combine_sources(&output_name, &sources) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(document) => cx.emit(Created {
                        name,
                        document: Arc::new(Mutex::new(document)),
                    }),
                    Err(error) => this.notice = Some(error),
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    fn render_row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.rows.get(index) else {
            return div().into_any_element();
        };
        let p = Palette::new(self.dark, WorkspaceAccent::Tools);
        let id = row.id;
        let selected = self.selected.contains(&id);
        let input = self.inputs.get(&id).cloned();
        let password = self.passwords.get(&id).cloned();
        let mut content = div()
            .id(("combine-row", id))
            .flex()
            .flex_col()
            .gap(scaled(5.))
            .p(scaled(8.))
            .border_b_1()
            .border_color(p.line)
            .bg(if selected {
                p.accent.opacity(0.10)
            } else {
                p.surface
            });
        let modified = row
            .source
            .modified
            .and_then(|date| std::time::SystemTime::now().duration_since(date).ok())
            .map(|elapsed| {
                let days = elapsed.as_secs() / 86400;
                if days == 0 {
                    "Today".into()
                } else {
                    format!("{days} days ago")
                }
            })
            .unwrap_or_else(|| "—".into());
        content = content.child(
            div()
                .flex()
                .items_center()
                .gap(scaled(8.))
                .child(
                    div()
                        .id(("combine-select", id))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                                if event.modifiers.shift {
                                    let first = this
                                        .anchor
                                        .unwrap_or(index)
                                        .min(this.rows.len().saturating_sub(1));
                                    for row in &this.rows[first.min(index)..=first.max(index)] {
                                        this.selected.insert(row.id);
                                    }
                                } else if event.modifiers.platform {
                                    if !this.selected.remove(&id) {
                                        this.selected.insert(id);
                                    }
                                    this.anchor = Some(index);
                                } else {
                                    this.selected.clear();
                                    this.selected.insert(id);
                                    this.anchor = Some(index);
                                }
                                window.focus(&this.focus);
                                cx.notify();
                            }),
                        )
                        .w(scaled(230.))
                        .min_w_0()
                        .text_ellipsis()
                        .child(format!(
                            "{} {}",
                            if selected { "☑" } else { "☐" },
                            row.source.name
                        )),
                )
                .when_some(input, |row, input| {
                    row.child(div().w(scaled(125.)).child(input))
                })
                .child(div().w(scaled(55.)).child(row.source.pages.to_string()))
                .child(div().w(scaled(80.)).child(format!(
                    "{:.1} MB",
                    row.source.original_size as f64 / 1_048_576.
                )))
                .child(div().w(scaled(95.)).child(modified)),
        );
        if let Some(problem) = &row.source.problem {
            content = content.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(scaled(8.))
                    .text_color(p.danger)
                    .child(problem.clone())
                    .when_some(password, |row, input| {
                        row.child(div().w(scaled(185.)).child(input))
                    })
                    .child(
                        ui::button(
                            ("combine-unlock", id),
                            "Unlock",
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.unlock(id, cx))),
                    ),
            );
        } else if row.source.encrypted {
            content = content.child(ui::caption(
                "The combined file will not keep this source’s security settings.",
                p,
            ));
        }
        if !row.range.trim().is_empty() {
            if let Err(error) = crate::pdf::parse_pages(&row.range, row.source.pages) {
                content = content.child(div().text_color(p.danger).child(error));
            }
        }
        content.into_any_element()
    }
}
impl Render for CombineView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.busy {
            window.focus(&self.focus);
        }
        let p = Palette::new(self.dark, WorkspaceAccent::Tools);
        let mut toolbar = ui::row()
            .flex_wrap()
            .child(
                ui::button("combine-add", "Add files…", p, ButtonVariant::Secondary)
                    .on_click(cx.listener(|this, _, _, cx| this.pick(false, cx))),
            )
            .child(
                ui::button("combine-folder", "Add folder…", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.pick(true, cx))),
            )
            .child(
                ui::button("combine-up", "Move up", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.move_selected(false, cx))),
            )
            .child(
                ui::button("combine-down", "Move down", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.move_selected(true, cx))),
            )
            .child(
                ui::button("combine-remove", "Remove", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.remove(cx))),
            )
            .child(
                ui::button("combine-select-all", "Select all", p, ButtonVariant::Ghost).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.selected = this.rows.iter().map(|row| row.id).collect();
                        cx.notify();
                    }),
                ),
            );
        if !self.undo.is_empty() {
            toolbar = toolbar.child(
                ui::button("combine-undo", "Undo", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.undo(false, cx))),
            );
        }
        if !self.redo.is_empty() {
            toolbar = toolbar.child(
                ui::button("combine-redo", "Redo", p, ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| this.undo(true, cx))),
            );
        }
        let mut headings = div()
            .flex()
            .gap(scaled(8.))
            .px(scaled(8.))
            .py(scaled(6.))
            .border_b_1()
            .border_color(p.line)
            .font_weight(FontWeight::SEMIBOLD);
        for (key, label, width) in [
            ("name", "File name", 230.),
            ("range", "Pages to take", 125.),
            ("pages", "Pages", 55.),
            ("size", "Size", 80.),
            ("modified", "Modified", 95.),
        ] {
            let mut heading = div()
                .id(SharedString::from(format!("combine-heading-{key}")))
                .w(scaled(width))
                .child(label);
            if key != "range" {
                heading = heading
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.sort_by(key, cx)));
            }
            headings = headings.child(heading);
        }
        let rows = list(
            self.list.clone(),
            cx.processor(|this, index: usize, _, cx| this.render_row(index, cx)),
        )
        .flex_1()
        .min_h_0();
        let table = div()
            .id("combine-table-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_x_scroll()
            .border_1()
            .border_color(p.line)
            .rounded(scaled(6.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w(scaled(740.))
                    .child(headings)
                    .child(rows),
            );
        let mut root=ui::workspace(p).relative().id("combine-workspace").track_focus(&self.focus).key_context("PdfCombine").p(scaled(18.)).gap(scaled(12.)).overflow_hidden()
            .on_action(cx.listener(|this,_:&CombineUndo,_,cx|{this.undo(false,cx);cx.stop_propagation();}))
            .on_action(cx.listener(|this,_:&CombineRedo,_,cx|{this.undo(true,cx);cx.stop_propagation();}))
            .on_key_down(cx.listener(|this,event:&gpui::KeyDownEvent,window,cx|{if !this.focus.is_focused(window){return;}if matches!(event.keystroke.key.as_str(),"backspace"|"delete"){this.remove(cx);cx.stop_propagation();}else if event.keystroke.modifiers.alt && matches!(event.keystroke.key.as_str(),"up"|"down"){this.move_selected(event.keystroke.key=="down",cx);cx.stop_propagation();}}))
            .on_drop(cx.listener(|this,paths:&ExternalPaths,_,cx|{this.add_paths(paths.paths().to_vec(),cx);cx.stop_propagation();}))
            .child(ui::section_header("Combine Files",p))
            .child(ui::caption("Files are combined from top to bottom. Leave Pages to take empty for every page, or enter a range such as 1-3,6.",p)).child(toolbar)
            .when(self.rows.is_empty(),|root|root.child(ui::caption("Add PDFs, images or text files. The combined PDF opens in a new tab.",p))).child(table)
            .child(ui::row().flex_wrap().child(ui::caption(format!("{} files · {} selected",self.rows.len(),self.selected.len()),p)).child(div().flex_1()).child(div().w(scaled(210.)).child(self.name.clone())).child(ui::button("combine-create",if self.busy{"Working…"}else{"Combine"},p,ButtonVariant::Primary).on_click(cx.listener(|this,_,_,cx|this.combine(cx)))));
        if let Some(notice) = &self.notice {
            root = root.child(
                div()
                    .text_size(scaled(12.))
                    .text_color(p.danger)
                    .child(notice.clone()),
            );
        }
        if self.busy {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(p.surface.opacity(0.75))
                    .child(ui::caption("Working…", p)),
            );
        }
        root
    }
}
