//! Prepare Form: native field placement, management and retained property dialogs.
//! Kept separate from the Reader canvas; the host forwards page-coordinate pointer events.
use super::*;
use crate::pdf::{FieldDraft, FieldTab, FieldTool};
use gpui::{AnyElement, App, Bounds, Pixels};
use pdfcraft_engine::{BorderStyle, CheckStyle, FieldFont, FieldProps, FormFieldKind, TabOrder};
use std::collections::BTreeMap;
#[path = "pdf_forms_advanced.rs"]
mod advanced;
#[path = "pdf_form_data_view.rs"]
mod data_tools;

#[derive(Default)]
pub(super) struct FormEditor {
    pub(super) active: bool,
    tool: Option<FieldTool>,
    widget: usize,
    grab: Option<Grab>,
    preview: Option<[f64; 4]>,
    properties: Option<Properties>,
    data_export: Option<data_tools::DataExport>,
}
#[derive(Clone)]
enum Grab {
    Draw {
        start: [f64; 2],
        page: usize,
        tool: FieldTool,
    },
    Move {
        start: [f64; 2],
        rect: [f64; 4],
        name: String,
        widget: usize,
    },
    Resize {
        rect: [f64; 4],
        name: String,
        widget: usize,
        left: bool,
        bottom: bool,
    },
}
struct Properties {
    draft: FieldDraft,
    fields: BTreeMap<&'static str, Entity<TextInput>>,
    error: Option<String>,
    focus: FocusHandle,
    focus_pending: bool,
    dirty: bool,
    _subscriptions: Vec<gpui::Subscription>,
}
impl Properties {
    fn new(draft: FieldDraft, dark: bool, cx: &mut Context<PdfView>) -> Self {
        let mut fields = BTreeMap::new();
        for (key, value) in [
            ("name", draft.name.clone()),
            ("tooltip", draft.tooltip.clone()),
            ("font_size", draft.font_size.to_string()),
            ("left", draft.position[0].to_string()),
            ("bottom", draft.position[1].to_string()),
            ("width", draft.position[2].to_string()),
            ("height", draft.position[3].to_string()),
            ("default", draft.default.clone()),
            ("max_len", draft.max_len.to_string()),
            ("new_option", String::new()),
        ] {
            fields.insert(key, cx.new(|cx| TextInput::new(&value, dark, cx)));
        }
        for (key, value, multiline) in advanced::initial_inputs(&draft) {
            fields.insert(
                key,
                cx.new(|cx| {
                    let mut input = TextInput::new(&value, dark, cx);
                    input.set_multiline(multiline, cx);
                    input
                }),
            );
        }
        let subscriptions = fields
            .values()
            .map(|input| {
                cx.subscribe(input, |this, _, _: &InputChanged, cx| {
                    if let Some(properties) = &mut this.form_editor.properties {
                        properties.dirty = true;
                    }
                    cx.emit(Changed);
                    cx.notify();
                })
            })
            .collect();
        Self {
            draft,
            fields,
            error: None,
            focus: cx.focus_handle(),
            focus_pending: true,
            dirty: false,
            _subscriptions: subscriptions,
        }
    }
    fn text(&self, key: &str, cx: &App) -> String {
        self.fields
            .get(key)
            .map(|input| input.read(cx).text().to_owned())
            .unwrap_or_default()
    }
    fn read_values(&self, cx: &App) -> Result<FieldDraft, String> {
        let mut draft = self.draft.clone();
        draft.name = self.text("name", cx);
        draft.tooltip = self.text("tooltip", cx);
        if !matches!(draft.kind, FormFieldKind::CheckBox | FormFieldKind::Radio) {
            draft.default = self.text("default", cx);
        }
        let number = |key: &str| {
            self.text(key, cx)
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("Enter a finite number for {key}"))
        };
        draft.font_size = number("font_size")?;
        for (index, key) in ["left", "bottom", "width", "height"]
            .into_iter()
            .enumerate()
        {
            draft.position[index] = number(key)?;
        }
        if draft.limit {
            draft.max_len = self
                .text("max_len", cx)
                .trim()
                .parse()
                .map_err(|_| "Enter a whole-number character limit".to_owned())?;
        }
        advanced::read_inputs(self, &mut draft, cx)?;
        Ok(draft)
    }
}
impl FormEditor {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut Context<PdfView>) {
        if let Some(properties) = &self.properties {
            for input in properties.fields.values() {
                input.update(cx, |input, cx| input.set_dark(dark, cx));
            }
        }
    }
    pub(super) fn focus_if_needed(&mut self, window: &mut Window) {
        if let Some(dialog) = &mut self.data_export {
            if dialog.focus_pending {
                dialog.focus(window);
                dialog.focus_pending = false;
            }
        }
        if let Some(properties) = &mut self.properties {
            if properties.focus_pending {
                window.focus(&properties.focus);
                properties.focus_pending = false;
            }
        }
    }
    pub(super) fn dirty(&self) -> bool {
        self.properties
            .as_ref()
            .is_some_and(|properties| properties.dirty)
    }
    pub(super) fn has_data_export(&self) -> bool {
        self.data_export.is_some()
    }
    pub(super) fn has_properties(&self) -> bool {
        self.properties.is_some()
    }
}
pub(super) struct FieldOverlay {
    pub rect: [f32; 4],
    pub label: String,
    pub selected: bool,
}
impl PdfView {
    pub(super) fn route_form_tool(
        &mut self,
        command: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !command.starts_with("form.") {
            return false;
        }
        if !self.editable {
            self.notice = Some("Open the original PDF to prepare form fields".into());
            cx.notify();
            return true;
        }
        if self.busy || self.field_dirty {
            self.notice = Some("Finish the current operation and apply form changes first".into());
            cx.notify();
            return true;
        }
        self.form_editor.active = true;
        self.forms = true;
        self.outline = false;
        self.other_panel = None;
        self.hand = false;
        self.ink = false;
        self.selection = None;
        window.focus(&self.focus);
        if let Some(tool) = FieldTool::from_command(command) {
            self.form_editor.tool = Some(tool);
            self.notice = Some(format!(
                "Click on the page to add a {}, or drag to set its size",
                tool.label()
            ));
            cx.notify();
            return true;
        }
        match command {
            "form.prepare" | "form.fields" => {
                self.form_editor.tool = None;
            }
            "form.detect" => self.form_operation(
                |doc| {
                    doc.detect_form_fields()
                        .map(|count| Some(format!("Detected {count} form fields")))
                },
                false,
                cx,
            ),
            "form.clear" => self.form_edit(Edit::ResetForm { names: None }, false, cx),
            "form.flatten" => self.form_edit(
                Edit::Flatten {
                    comments: false,
                    fields: true,
                },
                false,
                cx,
            ),
            "form.tab_order.row" | "form.tab_order.column" | "form.tab_order.structure" => self
                .form_edit(
                    Edit::SetTabOrder {
                        pages: (0..self.info.pages.len()).collect(),
                        order: match command {
                            "form.tab_order.row" => TabOrder::Row,
                            "form.tab_order.column" => TabOrder::Column,
                            _ => TabOrder::Structure,
                        },
                    },
                    false,
                    cx,
                ),
            "form.field.properties" => self.open_field_properties(cx),
            _ => {
                self.notice =
                    Some("This form workflow is not available in the GPUI port yet".into());
            }
        }
        cx.notify();
        true
    }
    fn form_edit(&mut self, edit: Edit, close_properties: bool, cx: &mut Context<Self>) {
        self.form_operation(
            move |doc| doc.apply(edit).map(|()| None),
            close_properties,
            cx,
        );
    }
    fn form_operation(
        &mut self,
        operation: impl FnOnce(&mut PdfDocument) -> Result<Option<String>, String> + Send + 'static,
        close_properties: bool,
        cx: &mut Context<Self>,
    ) {
        if self.busy || !self.editable {
            return;
        }
        self.busy = true;
        self.mutation = true;
        cx.emit(Changed);
        cx.notify();
        let session = self.session.clone();
        let old_names: Vec<_> = self.fields.iter().map(|field| field.name.clone()).collect();
        let task = cx.background_executor().spawn(async move {
            let mut doc = session
                .lock()
                .map_err(|_| "The PDF session could not be accessed".to_owned())?;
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
                    Ok(notice) => {
                        if let Some(field) = this
                            .fields
                            .iter()
                            .find(|field| !old_names.contains(&field.name))
                        {
                            this.selected_field = Some(field.name.clone());
                            this.form_editor.widget = 0;
                        } else if this.selected_field.as_ref().is_some_and(|name| {
                            !this.fields.iter().any(|field| &field.name == name)
                        }) {
                            this.selected_field = None;
                        }
                        this.notice = notice;
                        if close_properties {
                            this.form_editor.properties = None;
                        }
                        // Field deletion removes the focused action from the tree.
                        // Return keyboard commands to the retained Reader surface.
                        if !this.form_editor.has_properties() {
                            this.advanced_focus = true;
                        }
                    }
                    Err(error) => {
                        if let Some(properties) = &mut this.form_editor.properties {
                            properties.error = Some(error);
                        } else {
                            this.notice = Some(error);
                        }
                    }
                }
                cx.emit(Changed);
                this.load_page(cx);
                cx.notify();
            });
        })
        .detach();
    }
    fn open_field_properties(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.selected_field.clone() else {
            self.notice = Some("Select a form field first".into());
            return;
        };
        let widget = self.form_editor.widget;
        self.busy = true;
        cx.emit(Changed);
        let session = self.session.clone();
        let task = cx.background_executor().spawn(async move {
            session
                .lock()
                .map_err(|_| "The PDF session could not be accessed".to_owned())?
                .field_draft(&name, widget)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(draft) => {
                        this.form_editor.properties = Some(Properties::new(draft, this.dark, cx))
                    }
                    Err(error) => this.notice = Some(error),
                }
                cx.emit(Changed);
                cx.notify();
            });
        })
        .detach();
    }
    fn submit_field_properties(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(properties) = &mut self.form_editor.properties else {
            return;
        };
        let result = properties
            .read_values(cx)
            .and_then(|draft| draft.validated_props().map(|props| (draft.field, props)));
        match result {
            Ok((name, Some(props))) => self.form_edit(
                Edit::SetFieldProps {
                    name,
                    props: Box::new(props),
                },
                true,
                cx,
            ),
            Ok((_, None)) => {
                self.form_editor.properties = None;
                self.advanced_focus = true;
                cx.emit(Changed);
                cx.notify();
            }
            Err(error) => {
                properties.error = Some(error);
                cx.notify();
            }
        }
    }
    pub(super) fn preparing_form(&self) -> bool {
        self.form_editor.active && self.forms && self.form_editor.properties.is_none()
    }
    fn form_user_point(&self, position: gpui::Point<Pixels>) -> Option<[f64; 2]> {
        let point = self.view_point(position)?;
        Some(
            self.info
                .pages
                .get(self.page)?
                .view_to_user(point[0], point[1])
                .map(f64::from),
        )
    }
    pub(super) fn prepare_pointer_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.preparing_form() {
            return false;
        }
        if self.busy || !self.editable {
            return true;
        }
        let Some(at) = self.form_user_point(event.position) else {
            return true;
        };
        if let Some(tool) = self.form_editor.tool {
            self.form_editor.grab = Some(Grab::Draw {
                start: at,
                page: self.page,
                tool,
            });
            self.form_editor.preview = None;
            cx.notify();
            return true;
        }
        let hit = self.fields.iter().rev().find_map(|field| {
            field
                .widgets
                .iter()
                .enumerate()
                .rev()
                .find(|(_, widget)| {
                    widget.page == Some(self.page)
                        && at[0] >= widget.rect[0] - 4.
                        && at[0] <= widget.rect[2] + 4.
                        && at[1] >= widget.rect[1] - 4.
                        && at[1] <= widget.rect[3] + 4.
                })
                .map(|(index, widget)| (field.name.clone(), index, widget.rect, widget.locked))
        });
        if let Some((name, widget, rect, locked)) = hit {
            self.selected_field = Some(name.clone());
            self.form_editor.widget = widget;
            if event.click_count >= 2 {
                self.open_field_properties(cx);
                return true;
            }
            if !locked {
                let corner_x = if (at[0] - rect[0]).abs() < 5. {
                    Some(true)
                } else if (at[0] - rect[2]).abs() < 5. {
                    Some(false)
                } else {
                    None
                };
                let corner_y = if (at[1] - rect[1]).abs() < 5. {
                    Some(true)
                } else if (at[1] - rect[3]).abs() < 5. {
                    Some(false)
                } else {
                    None
                };
                self.form_editor.grab = Some(match (corner_x, corner_y) {
                    (Some(left), Some(bottom)) => Grab::Resize {
                        rect,
                        name,
                        widget,
                        left,
                        bottom,
                    },
                    _ => Grab::Move {
                        start: at,
                        rect,
                        name,
                        widget,
                    },
                });
                self.form_editor.preview = Some(rect);
            }
        } else {
            self.selected_field = None;
            self.form_editor.preview = None;
        }
        cx.notify();
        true
    }
    pub(super) fn prepare_pointer_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(grab) = self.form_editor.grab.clone() else {
            return self.preparing_form();
        };
        let Some(at) = self.form_user_point(event.position) else {
            return true;
        };
        let rect = match grab {
            Grab::Draw { start, .. } => [
                start[0].min(at[0]),
                start[1].min(at[1]),
                start[0].max(at[0]),
                start[1].max(at[1]),
            ],
            Grab::Move { start, rect, .. } => {
                let dx = at[0] - start[0];
                let dy = at[1] - start[1];
                [rect[0] + dx, rect[1] + dy, rect[2] + dx, rect[3] + dy]
            }
            Grab::Resize {
                rect, left, bottom, ..
            } => {
                let mut rect = rect;
                if left {
                    rect[0] = at[0].min(rect[2] - 4.);
                } else {
                    rect[2] = at[0].max(rect[0] + 4.);
                }
                if bottom {
                    rect[1] = at[1].min(rect[3] - 4.);
                } else {
                    rect[3] = at[1].max(rect[1] + 4.);
                }
                rect
            }
        };
        self.form_editor.preview = Some(rect);
        cx.notify();
        true
    }
    pub(super) fn prepare_pointer_up(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(grab) = self.form_editor.grab.take() else {
            return self.preparing_form();
        };
        let preview = self.form_editor.preview.take();
        let edit = match grab {
            Grab::Draw { start, page, tool } => {
                let (w, h) = tool.default_size();
                let default = [start[0], start[1] - h, start[0] + w, start[1]];
                let rect = preview
                    .filter(|rect| rect[2] - rect[0] >= 4. && rect[3] - rect[1] >= 4.)
                    .unwrap_or(default);
                let join = self
                    .selected_field
                    .as_ref()
                    .and_then(|name| self.fields.iter().find(|field| &field.name == name));
                Edit::AddField {
                    page,
                    rect,
                    kind: tool.new_field(join),
                    name: None,
                }
            }
            Grab::Move {
                rect, name, widget, ..
            }
            | Grab::Resize {
                rect, name, widget, ..
            } => {
                let Some(changed) =
                    preview.filter(|new| new.iter().zip(rect).any(|(a, b)| (a - b).abs() > 0.01))
                else {
                    cx.notify();
                    return true;
                };
                Edit::SetFieldProps {
                    name,
                    props: Box::new(FieldProps {
                        rect: Some((widget, changed)),
                        ..Default::default()
                    }),
                }
            }
        };
        self.form_edit(edit, false, cx);
        true
    }
    pub(super) fn prepare_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.preparing_form() || self.busy {
            return false;
        }
        match event.keystroke.key.as_str() {
            "escape" => {
                self.form_editor.tool = None;
                self.form_editor.grab = None;
                self.form_editor.preview = None;
            }
            "backspace" | "delete" => {
                if let Some(name) = self.selected_field.clone() {
                    self.form_edit(Edit::DeleteField { name }, false, cx);
                }
            }
            _ => return false,
        }
        cx.stop_propagation();
        cx.notify();
        true
    }
    pub(super) fn prepare_shapes(&self, page: usize) -> Vec<FieldOverlay> {
        if !self.preparing_form() {
            return vec![];
        }
        let Some(info) = self.info.pages.get(page) else {
            return vec![];
        };
        let mut shapes = Vec::new();
        for field in self.fields.iter() {
            for (index, widget) in field
                .widgets
                .iter()
                .enumerate()
                .filter(|(_, widget)| widget.page == Some(page))
            {
                let selected = self.selected_field.as_ref() == Some(&field.name)
                    && self.form_editor.widget == index;
                let rect = if selected && !matches!(self.form_editor.grab, Some(Grab::Draw { .. }))
                {
                    self.form_editor.preview.unwrap_or(widget.rect)
                } else {
                    widget.rect
                };
                let a = info.user_to_view(rect[0] as f32, rect[1] as f32);
                let b = info.user_to_view(rect[2] as f32, rect[3] as f32);
                shapes.push(FieldOverlay {
                    rect: [
                        a[0].min(b[0]),
                        a[1].min(b[1]),
                        a[0].max(b[0]),
                        a[1].max(b[1]),
                    ],
                    label: field.name.clone(),
                    selected,
                });
            }
        }
        if matches!(self.form_editor.grab,Some(Grab::Draw{page:p,..})if p==page) {
            if let Some(rect) = self.form_editor.preview {
                let a = info.user_to_view(rect[0] as f32, rect[1] as f32);
                let b = info.user_to_view(rect[2] as f32, rect[3] as f32);
                shapes.push(FieldOverlay {
                    rect: [
                        a[0].min(b[0]),
                        a[1].min(b[1]),
                        a[0].max(b[0]),
                        a[1].max(b[1]),
                    ],
                    label: String::new(),
                    selected: true,
                });
            }
        }
        shapes
    }
    pub(super) fn form_management_panel(
        &self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let mut panel = ui::column()
            .id("pdf-prepare-fields")
            .w(scaled(230.))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .p(scaled(12.))
            .border_l_1()
            .border_color(p.line)
            .child(ui::section_header("Fields", p));
        panel = panel.child(
            ui::button(
                "pdf-form-preview",
                "Preview form",
                p,
                ButtonVariant::Secondary,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.form_editor.active = false;
                this.form_editor.tool = None;
                this.form_editor.grab = None;
                this.form_editor.preview = None;
                cx.notify();
            })),
        );
        panel = panel.child(
            ui::button(
                "prepare-merge-data",
                "Merge data files…",
                p,
                ButtonVariant::Ghost,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.route_form_data("form.merge_data", cx);
            })),
        );
        if self.fields.is_empty() {
            panel = panel.child(ui::caption(
                "Choose a field tool, then click or drag on the page.",
                p,
            ));
        }
        for (index, field) in self.fields.iter().enumerate().take(2000) {
            let name = field.name.clone();
            let chosen = self.selected_field.as_ref() == Some(&name);
            panel = panel.child(
                ui::button(
                    ("prepare-field", index),
                    name.clone(),
                    p,
                    if chosen {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .justify_start()
                .overflow_hidden()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.form_editor.tool = None;
                    this.form_editor.widget = 0;
                    this.select_field(name.clone(), cx);
                    window.focus(&this.focus);
                })),
            );
        }
        if let Some(name) = &self.selected_field {
            let delete = name.clone();
            let earlier = name.clone();
            let later = name.clone();
            panel = panel
                .child(
                    ui::button(
                        "prepare-properties",
                        "Properties…",
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.open_field_properties(cx))),
                )
                .child(
                    ui::button("prepare-delete", "Delete field", p, ButtonVariant::Ghost).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.form_edit(
                                Edit::DeleteField {
                                    name: delete.clone(),
                                },
                                false,
                                cx,
                            )
                        }),
                    ),
                )
                .child(
                    ui::button(
                        "prepare-tab-up",
                        "Move up in tab order",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.form_edit(
                            Edit::MoveInTabOrder {
                                name: earlier.clone(),
                                earlier: true,
                            },
                            false,
                            cx,
                        )
                    })),
                )
                .child(
                    ui::button(
                        "prepare-tab-down",
                        "Move down in tab order",
                        p,
                        ButtonVariant::Ghost,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.form_edit(
                            Edit::MoveInTabOrder {
                                name: later.clone(),
                                earlier: false,
                            },
                            false,
                            cx,
                        )
                    })),
                );
        }
        panel
    }
}
/// Paint in the host canvas after the document raster. The mapping includes page and view rotation.
pub(super) fn paint_field_overlays(
    shapes: &[FieldOverlay],
    map: impl Fn([f32; 2]) -> gpui::Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    for shape in shapes {
        let a = map([shape.rect[0], shape.rect[1]]);
        let b = map([shape.rect[2], shape.rect[3]]);
        let bounds = Bounds::new(
            point(a.x.min(b.x), a.y.min(b.y)),
            size((a.x - b.x).abs(), (a.y - b.y).abs()),
        );
        window.paint_quad(fill(
            bounds,
            gpui::rgba(if shape.selected {
                0x1473e63d
            } else {
                0x1b345426
            }),
        ));
        window.paint_quad(gpui::outline(
            bounds,
            gpui::rgb(0x1473e6),
            gpui::BorderStyle::Solid,
        ));
        if shape.selected {
            for at in [
                bounds.origin,
                point(bounds.right(), bounds.top()),
                point(bounds.left(), bounds.bottom()),
                point(bounds.right(), bounds.bottom()),
            ] {
                window.paint_quad(fill(
                    Bounds::new(at - point(px(3.), px(3.)), size(px(6.), px(6.))),
                    gpui::rgb(0x1473e6),
                ));
            }
        }
        if !shape.label.is_empty() {
            let font = window.text_style().font();
            let text = shape.label.clone();
            let line = window.text_system().shape_line(
                text.clone().into(),
                scaled(10.),
                &[gpui::TextRun {
                    len: text.len(),
                    font,
                    color: gpui::rgb(0x134f97).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
                None,
            );
            let _ = line.paint(
                bounds.origin + point(px(3.), px(2.)),
                scaled(13.),
                window,
                cx,
            );
        }
    }
}

impl PdfView {
    fn property_change(&mut self, change: impl FnOnce(&mut FieldDraft), cx: &mut Context<Self>) {
        if let Some(properties) = &mut self.form_editor.properties {
            change(&mut properties.draft);
            properties.dirty |= properties.draft.props().is_some();
            properties.error = None;
        }
        cx.emit(Changed);
        cx.notify();
    }
    fn property_input(&self, key: &'static str, label: &'static str, p: Palette) -> AnyElement {
        let Some(input) = self
            .form_editor
            .properties
            .as_ref()
            .and_then(|properties| properties.fields.get(key))
        else {
            return div().into_any_element();
        };
        div()
            .flex()
            .flex_col()
            .gap(scaled(4.))
            .min_w_0()
            .child(ui::caption(label, p))
            .child(input.clone())
            .into_any_element()
    }
    fn property_option(
        &self,
        id: impl Into<gpui::ElementId>,
        label: impl Into<SharedString>,
        selected: bool,
        change: impl Fn(&mut FieldDraft) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        ui::button(
            id,
            label,
            self.palette(),
            if selected {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            },
        )
        .on_click(cx.listener(move |this, _, _, cx| this.property_change(&change, cx)))
        .into_any_element()
    }
    fn property_toggle(
        &self,
        key: &'static str,
        label: &'static str,
        on: bool,
        change: impl Fn(&mut FieldDraft) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        ui::button(
            SharedString::from(format!("field-toggle-{key}")),
            format!("{} {label}", if on { "☑" } else { "☐" }),
            self.palette(),
            ButtonVariant::Ghost,
        )
        .h_auto()
        .min_h(scaled(30.))
        .w_full()
        .min_w_0()
        .justify_start()
        .py(scaled(5.))
        .whitespace_normal()
        .on_click(cx.listener(move |this, _, _, cx| this.property_change(&change, cx)))
        .into_any_element()
    }
    fn property_flag(
        &self,
        key: &'static str,
        label: &'static str,
        bit: u32,
        inverted: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = self
            .form_editor
            .properties
            .as_ref()
            .is_some_and(|properties| (properties.draft.flags & bit != 0) != inverted);
        self.property_toggle(
            key,
            label,
            on,
            move |draft| {
                draft.flags ^= bit;
                if bit == pdfcraft_engine::field_flags::COMB && draft.flags & bit != 0 {
                    draft.limit = true;
                    draft.multiline = false;
                    draft.flags &= !(pdfcraft_engine::field_flags::PASSWORD
                        | pdfcraft_engine::field_flags::FILE_SELECT);
                }
            },
            cx,
        )
    }
    fn property_colors(
        &self,
        key: &'static str,
        label: &'static str,
        current: Option<[f64; 3]>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.palette();
        let mut row = div().flex().flex_wrap().gap(scaled(5.));
        if key != "text" {
            row = row.child(self.property_option(
                SharedString::from(format!("field-color-{key}-none")),
                "No color",
                current.is_none(),
                move |draft| {
                    if let Some(look) = &mut draft.look {
                        if key == "border" {
                            look.border = None;
                        } else {
                            look.fill = None;
                        }
                    }
                },
                cx,
            ));
        }
        for (index, (name, color)) in [
            ("Yellow", [1.0, 0.94, 0.0]),
            ("Orange", [1.0, 0.54, 0.0]),
            ("Red", [0.89, 0.13, 0.13]),
            ("Pink", [1.0, 0.37, 0.64]),
            ("Purple", [0.54, 0.25, 0.82]),
            ("Blue", [0.0, 0.47, 0.84]),
            ("Light blue", [0.36, 0.75, 0.98]),
            ("Green", [0.18, 0.62, 0.36]),
            ("Gray", [0.5, 0.5, 0.5]),
            ("Black", [0.0, 0.0, 0.0]),
        ]
        .into_iter()
        .enumerate()
        {
            let rgb = ((color[0] * 255.) as u32) << 16
                | ((color[1] * 255.) as u32) << 8
                | (color[2] * 255.) as u32;
            row = row.child(
                div()
                    .id(SharedString::from(format!("field-color-{key}-{index}")))
                    .tab_index(0)
                    .size(scaled(25.))
                    .border_2()
                    .border_color(if current == Some(color) {
                        p.accent
                    } else {
                        p.line
                    })
                    .rounded(scaled(4.))
                    .bg(gpui::rgb(rgb))
                    .cursor_pointer()
                    .tooltip(move |_, cx| ui::tooltip(name, p, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.property_change(
                            |draft| {
                                if let Some(look) = &mut draft.look {
                                    match key {
                                        "text" => look.text = color,
                                        "border" => look.border = Some(color),
                                        _ => look.fill = Some(color),
                                    }
                                }
                            },
                            cx,
                        )
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(scaled(5.))
            .child(ui::caption(label, p))
            .child(row)
            .into_any_element()
    }
    pub(super) fn field_properties_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(properties) = &self.form_editor.properties else {
            return div().into_any_element();
        };
        let draft = &properties.draft;
        let p = self.palette();
        let mut tabs = div().flex().flex_wrap().gap(scaled(4.));
        for (tab, label) in draft.tabs() {
            tabs = tabs.child(self.property_option(
                SharedString::from(format!("field-tab-{label}")),
                label,
                draft.tab == tab,
                move |draft| draft.tab = tab,
                cx,
            ));
        }
        let mut body = div()
            .id("field-properties-scroll")
            .flex()
            .flex_col()
            .gap(scaled(10.))
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll();
        let locked = draft.initially_locked() && draft.locked;
        if self.busy {
            body = body.child(ui::caption("Applying field properties…", p));
        } else if locked {
            body = body.child(ui::caption(
                "This field is locked. Unlock it to change its properties.",
                p,
            ));
        } else {
            match draft.tab {
                FieldTab::General => {
                    body = body
                        .child(self.property_input("name", "Name", p))
                        .child(self.property_input("tooltip", "Tooltip", p))
                        .child(ui::section_header("Common Properties", p))
                        .child(self.property_toggle(
                            "read-only",
                            "Read Only",
                            draft.read_only,
                            |draft| draft.read_only = !draft.read_only,
                            cx,
                        ))
                        .child(self.property_toggle(
                            "required",
                            "Required",
                            draft.required,
                            |draft| draft.required = !draft.required,
                            cx,
                        ));
                }
                FieldTab::Appearance => {
                    body = body.child(self.property_input("font_size", "Font Size (0 = Auto)", p));
                    if let Some(look) = draft.look {
                        let mut fonts = div()
                            .flex()
                            .flex_wrap()
                            .gap(scaled(4.))
                            .child(ui::caption("Font", p));
                        for font in FieldFont::ALL {
                            fonts = fonts.child(self.property_option(
                                SharedString::from(format!("field-font-{}", font.label())),
                                font.label(),
                                look.font == font,
                                move |draft| {
                                    if let Some(look) = &mut draft.look {
                                        look.font = font
                                    }
                                },
                                cx,
                            ));
                        }
                        body = body
                            .child(fonts)
                            .child(self.property_colors("text", "Text Color", Some(look.text), cx))
                            .child(ui::section_header("Borders and Colors", p))
                            .child(self.property_colors("border", "Border Color", look.border, cx))
                            .child(self.property_colors("fill", "Fill Color", look.fill, cx));
                        let mut widths = div()
                            .flex()
                            .flex_wrap()
                            .gap(scaled(4.))
                            .child(ui::caption("Line Thickness", p));
                        for (width, label) in [(1., "Thin"), (2., "Medium"), (3., "Thick")] {
                            widths = widths.child(self.property_option(
                                SharedString::from(format!("field-line-{label}")),
                                label,
                                look.width == width,
                                move |draft| {
                                    if let Some(look) = &mut draft.look {
                                        look.width = width
                                    }
                                },
                                cx,
                            ));
                        }
                        let mut styles = div()
                            .flex()
                            .flex_wrap()
                            .gap(scaled(4.))
                            .child(ui::caption("Line Style", p));
                        for style in BorderStyle::ALL {
                            styles = styles.child(self.property_option(
                                SharedString::from(format!("field-style-{}", style.label())),
                                style.label(),
                                look.style == style,
                                move |draft| {
                                    if let Some(look) = &mut draft.look {
                                        look.style = style
                                    }
                                },
                                cx,
                            ));
                        }
                        body = body.child(widths).child(styles);
                    }
                }
                FieldTab::Position => {
                    for (key, label) in [
                        ("left", "Left (pt)"),
                        ("bottom", "Bottom (pt)"),
                        ("width", "Width (pt)"),
                        ("height", "Height (pt)"),
                    ] {
                        body = body.child(self.property_input(key, label, p));
                    }
                    body = body.child(ui::caption("Points from the page's bottom-left corner.", p));
                    let mut rotation = div()
                        .flex()
                        .flex_wrap()
                        .gap(scaled(4.))
                        .child(ui::caption("Rotation", p));
                    for value in [0, 90, 180, 270] {
                        rotation = rotation.child(
                            ui::button(
                                SharedString::from(format!("field-rotation-{value}")),
                                format!("{value}°"),
                                p,
                                if draft.rotation == value {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if let Some(properties) = &mut this.form_editor.properties {
                                        if let Ok(mut draft) = properties.read_values(cx) {
                                            if (draft.rotation % 180 == 0) != (value % 180 == 0) {
                                                let [x, y, w, h] = draft.position;
                                                draft.position = [
                                                    x + w / 2. - h / 2.,
                                                    y + h / 2. - w / 2.,
                                                    h,
                                                    w,
                                                ];
                                                for (index, key) in
                                                    ["left", "bottom", "width", "height"]
                                                        .into_iter()
                                                        .enumerate()
                                                {
                                                    if let Some(input) = properties.fields.get(key)
                                                    {
                                                        input.update(cx, |input, cx| {
                                                            input.set_text(
                                                                &draft.position[index].to_string(),
                                                                cx,
                                                            )
                                                        });
                                                    }
                                                }
                                            }
                                            draft.rotation = value;
                                            properties.draft = draft;
                                        } else {
                                            properties.error = Some(
                                                "Enter valid position values before rotating"
                                                    .into(),
                                            );
                                        }
                                    }
                                    cx.notify();
                                },
                            )),
                        );
                    }
                    body = body.child(rotation);
                }
                FieldTab::Options => {
                    use pdfcraft_engine::field_flags as ff;
                    match draft.kind {
                        FormFieldKind::Text => {
                            let mut align = div()
                                .flex()
                                .flex_wrap()
                                .gap(scaled(4.))
                                .child(ui::caption("Alignment", p));
                            for (value, label) in [(0, "Left"), (1, "Center"), (2, "Right")] {
                                align = align.child(self.property_option(
                                    SharedString::from(format!("field-align-{label}")),
                                    label,
                                    draft.quadding == value,
                                    move |draft| draft.quadding = value,
                                    cx,
                                ));
                            }
                            body = body
                                .child(align)
                                .child(self.property_input("default", "Default Value", p))
                                .child(self.property_toggle(
                                    "multiline",
                                    "Multi-line",
                                    draft.multiline,
                                    |draft| draft.multiline = !draft.multiline,
                                    cx,
                                ))
                                .child(self.property_flag(
                                    "scroll",
                                    "Scroll long text",
                                    ff::DO_NOT_SCROLL,
                                    true,
                                    cx,
                                ))
                                .child(self.property_flag(
                                    "rich",
                                    "Allow Rich Text Formatting",
                                    ff::RICH_TEXT,
                                    false,
                                    cx,
                                ))
                                .child(self.property_toggle(
                                    "limit",
                                    "Limit characters",
                                    draft.limit,
                                    |draft| draft.limit = !draft.limit,
                                    cx,
                                ));
                            if draft.limit {
                                body = body.child(self.property_input(
                                    "max_len",
                                    "Maximum characters",
                                    p,
                                ));
                            }
                            body = body
                                .child(self.property_flag(
                                    "password",
                                    "Password",
                                    ff::PASSWORD,
                                    false,
                                    cx,
                                ))
                                .child(self.property_flag(
                                    "file",
                                    "Field is used for file selection",
                                    ff::FILE_SELECT,
                                    false,
                                    cx,
                                ))
                                .child(self.property_flag(
                                    "spelling",
                                    "Check spelling",
                                    ff::DO_NOT_SPELL_CHECK,
                                    true,
                                    cx,
                                ))
                                .child(self.property_flag(
                                    "comb",
                                    "Comb of characters",
                                    ff::COMB,
                                    false,
                                    cx,
                                ));
                        }
                        FormFieldKind::CheckBox | FormFieldKind::Radio => {
                            let on = !draft.default.is_empty();
                            body = body.child(self.property_toggle(
                                "checked",
                                "Checked by default",
                                on,
                                |draft| {
                                    draft.default = if draft.default.is_empty() {
                                        draft.on_state.clone()
                                    } else {
                                        String::new()
                                    }
                                },
                                cx,
                            ));
                            if let Some(current) = draft.check_style {
                                let mut styles = div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(scaled(4.))
                                    .child(ui::caption("Button Style", p));
                                for style in CheckStyle::ALL {
                                    styles = styles.child(self.property_option(
                                        SharedString::from(format!(
                                            "field-check-{}",
                                            style.label()
                                        )),
                                        style.label(),
                                        current == style,
                                        move |draft| draft.check_style = Some(style),
                                        cx,
                                    ));
                                }
                                body = body.child(styles);
                            }
                            if draft.kind == FormFieldKind::Radio {
                                body = body.child(self.property_flag(
                                    "unison",
                                    "Buttons with the same name and value are selected in unison",
                                    ff::RADIOS_IN_UNISON,
                                    false,
                                    cx,
                                ));
                            }
                        }
                        FormFieldKind::Combo | FormFieldKind::List => {
                            body = body
                                .child(self.property_input("new_option", "Item", p))
                                .child(
                                    ui::button(
                                        "field-add-item",
                                        "Add",
                                        p,
                                        ButtonVariant::Secondary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            if let Some(properties) =
                                                &mut this.form_editor.properties
                                            {
                                                let value = properties
                                                    .text("new_option", cx)
                                                    .trim()
                                                    .to_owned();
                                                if !value.is_empty() {
                                                    properties.draft.options.push(value);
                                                    if let Some(input) =
                                                        properties.fields.get("new_option")
                                                    {
                                                        input.update(cx, |input, cx| {
                                                            input.set_text("", cx)
                                                        });
                                                    }
                                                }
                                            }
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(ui::section_header("Item List", p));
                            for (index, option) in draft.options.iter().enumerate() {
                                let mut row = div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(scaled(5.))
                                    .child(div().flex_1().min_w_0().child(option.clone()));
                                if index > 0 {
                                    row = row.child(self.property_option(
                                        ("field-option-up", index),
                                        "Up",
                                        false,
                                        move |draft| {
                                            if index < draft.options.len() {
                                                draft.options.swap(index - 1, index);
                                            }
                                        },
                                        cx,
                                    ));
                                }
                                row = row.child(self.property_option(
                                    ("field-option-delete", index),
                                    "Delete",
                                    false,
                                    move |draft| {
                                        if index < draft.options.len() {
                                            draft.options.remove(index);
                                        }
                                    },
                                    cx,
                                ));
                                body = body.child(row);
                            }
                            body = body
                                .child(self.property_input("default", "Default Value", p))
                                .child(self.property_flag(
                                    "sort",
                                    "Sort items",
                                    ff::SORT,
                                    false,
                                    cx,
                                ));
                            if draft.kind == FormFieldKind::Combo {
                                body = body
                                    .child(self.property_flag(
                                        "custom",
                                        "Allow user to enter custom text",
                                        ff::EDIT,
                                        false,
                                        cx,
                                    ))
                                    .child(self.property_flag(
                                        "spelling",
                                        "Check spelling",
                                        ff::DO_NOT_SPELL_CHECK,
                                        true,
                                        cx,
                                    ));
                            } else {
                                body = body.child(self.property_flag(
                                    "multiple",
                                    "Multiple selection",
                                    ff::MULTI_SELECT,
                                    false,
                                    cx,
                                ));
                            }
                            body = body.child(self.property_flag(
                                "commit",
                                "Commit selected value immediately",
                                ff::COMMIT_ON_SEL_CHANGE,
                                false,
                                cx,
                            ));
                        }
                        _ => {}
                    }
                }
                _ => {
                    body = body.child(self.advanced_property_body(cx));
                }
            }
        }
        if let Some(error) = &properties.error {
            body = body.child(div().text_color(p.danger).child(error.clone()));
        }
        let mut actions = div().flex().flex_wrap().justify_end().gap(scaled(8.));
        if !self.busy {
            body = body.child(self.property_toggle(
                "locked",
                "Locked",
                draft.locked,
                |draft| draft.locked = !draft.locked,
                cx,
            ));
            actions = actions
                .child(
                    ui::button("field-properties-cancel", "Cancel", p, ButtonVariant::Ghost)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.form_editor.properties = None;
                            window.focus(&this.focus);
                            cx.emit(Changed);
                            cx.notify();
                        })),
                )
                .child(
                    ui::button("field-properties-ok", "OK", p, ButtonVariant::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.submit_field_properties(cx))),
                );
        }
        div()
            .id("field-properties-backdrop")
            .key_context("PdfFieldProperties")
            .track_focus(&properties.focus)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(scaled(20.))
            .bg(gpui::black().opacity(0.25))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !this.busy {
                    this.form_editor.properties = None;
                    window.focus(&this.focus);
                    cx.emit(Changed);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(scaled(12.))
                    .w(scaled(600.))
                    .max_w_full()
                    .max_h_full()
                    .min_h_0()
                    .min_w_0()
                    .p(scaled(18.))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.line)
                    .rounded(scaled(8.))
                    .shadow_lg()
                    .child(
                        div()
                            .text_size(scaled(18.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(draft.title()),
                    )
                    .child(tabs)
                    .child(body)
                    .child(actions),
            )
            .into_any_element()
    }
}
