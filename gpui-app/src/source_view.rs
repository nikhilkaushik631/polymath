//! Retained read-only source/table view; no file writes or implicit folder access.
use crate::{
    components as ui,
    components::ButtonVariant,
    documents::FileKind,
    editors::input::{Submitted, TextInput},
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use std::sync::Arc;
#[path = "source_svg.rs"]
mod source_svg;

actions!(source_view, [CopySelection, SelectAll]);

pub struct SourceView {
    text: Arc<str>,
    svg: Option<Arc<RenderImage>>,
    svg_loading: bool,
    svg_error: Option<String>,
    focus: FocusHandle,
    selection: Option<((usize, usize), (usize, usize))>,
    selecting: bool,
    lines: Arc<Vec<String>>,
    table: Option<Arc<Vec<Vec<String>>>>,
    table_header: usize,
    table_widths: Vec<f32>,
    table_visible: Arc<Vec<usize>>,
    column_drag: Option<(usize, f32, f32)>,
    source: bool,
    dark: bool,
    language: String,
    search: Entity<TextInput>,
    matches: Vec<usize>,
    selected_match: usize,
    scroll: UniformListScrollHandle,
    outline: bool,
    status: String,
    subscriptions: Vec<Subscription>,
}
impl SourceView {
    pub fn toggle_outline(&mut self, cx: &mut Context<Self>) {
        self.outline = !self.outline;
        cx.notify();
    }

    pub fn new(
        text: Arc<str>,
        kind: FileKind,
        delimiter: u8,
        language: &str,
        dark: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.bind_keys([
            KeyBinding::new(
                "cmd-c",
                CopySelection,
                Some("SourceView && !PolymathTextInput"),
            ),
            KeyBinding::new("cmd-a", SelectAll, Some("SourceView && !PolymathTextInput")),
        ]);
        let lines = Arc::new(text.lines().map(str::to_owned).collect::<Vec<_>>());
        let mut status = String::new();
        let table = if kind == FileKind::Table {
            let mut reader = csv::ReaderBuilder::new()
                .delimiter(delimiter)
                .has_headers(false)
                .flexible(true)
                .from_reader(text.as_bytes());
            let records = reader
                .records()
                .take(100_001)
                .map(|r| r.map(|r| r.iter().map(str::to_owned).collect::<Vec<_>>()))
                .collect::<Result<Vec<_>, _>>();
            match records {
                Ok(records) if records.len() <= 100_000 => Some(Arc::new(records)),
                Ok(_) => {
                    status = "This table has more than 100,000 rows. Showing source.".into();
                    None
                }
                Err(error) => {
                    status = format!("Could not parse table: {error}");
                    None
                }
            }
        } else {
            None
        };
        let (table_header, table_widths, table_visible) = table
            .as_ref()
            .map(|rows| {
                let widest = rows.iter().take(32).map(Vec::len).max().unwrap_or(1);
                let header = rows
                    .iter()
                    .take(32)
                    .position(|r| r.len() == widest)
                    .unwrap_or(0);
                let count = rows.iter().map(Vec::len).max().unwrap_or(0).min(256);
                let mut widths = vec![108.0_f32; count];
                for row in rows.iter() {
                    for (i, value) in row.iter().take(count).enumerate() {
                        widths[i] =
                            widths[i].max((18.0 + value.chars().count() as f32 * 7.1).min(340.0));
                    }
                }
                (
                    header,
                    widths,
                    Arc::new(((header + 1)..rows.len()).collect::<Vec<_>>()),
                )
            })
            .unwrap_or((0, Vec::new(), Arc::new(Vec::new())));
        let search = cx.new(|cx| TextInput::new("", dark, cx));
        let subscription = cx.subscribe(&search, |this, _, _: &Submitted, cx| this.find(cx));
        let mut view = Self {
            svg: None,
            svg_loading: false,
            svg_error: None,
            text,
            focus: cx.focus_handle(),
            selection: None,
            selecting: false,
            lines,
            table,
            table_header,
            table_widths,
            table_visible,
            column_drag: None,
            source: kind != FileKind::Table,
            dark,
            language: language.to_owned(),
            search,
            matches: Vec::new(),
            selected_match: 0,
            scroll: UniformListScrollHandle::new(),
            outline: false,
            status,
            subscriptions: vec![subscription],
        };
        if language.eq_ignore_ascii_case("svg") {
            view.svg_loading = true;
            let source = view.text.clone();
            let task = cx
                .background_executor()
                .spawn(async move { source_svg::render(&source) });
            cx.spawn(async move |this, cx| {
                let result = task.await;
                let _ = this.update(cx, |this, cx| {
                    this.svg_loading = false;
                    match result {
                        Ok(image) => this.svg = Some(image),
                        Err(error) => this.svg_error = Some(error),
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        view
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark != dark {
            self.dark = dark;
            self.search.update(cx, |v, cx| v.set_dark(dark, cx));
            cx.notify();
        }
    }
    fn selection_text(&self) -> String {
        let Some((a, b)) = self.selection else {
            return String::new();
        };
        let (start, end) = if a <= b { (a, b) } else { (b, a) };
        if start == end {
            return String::new();
        }
        (start.0..=end.0)
            .filter_map(|index| {
                let line = self.lines.get(index)?;
                let begin = if index == start.0 { start.1 } else { 0 };
                let finish = if index == end.0 { end.1 } else { line.len() };
                line.get(begin..finish).map(str::to_owned)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn copy_selection(&mut self, _: &CopySelection, _: &mut Window, cx: &mut Context<Self>) {
        let text = self.selection_text();
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }
    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(last) = self.lines.last() {
            self.selection = Some(((0, 0), (self.lines.len() - 1, last.len())));
        }
        cx.notify();
    }
    fn find(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text().to_lowercase();
        if !self.source {
            if let Some(rows) = &self.table {
                self.table_visible = Arc::new(
                    ((self.table_header + 1)..rows.len())
                        .filter(|&i| {
                            query.is_empty()
                                || rows[i]
                                    .iter()
                                    .any(|cell| cell.to_lowercase().contains(&query))
                        })
                        .collect(),
                );
                self.status = format!(
                    "{} of {} rows · {} columns",
                    self.table_visible.len(),
                    rows.len().saturating_sub(self.table_header + 1),
                    self.table_widths.len()
                );
                cx.notify();
                return;
            }
        }
        self.matches = if query.is_empty() {
            Vec::new()
        } else {
            self.lines
                .iter()
                .enumerate()
                .filter_map(|(i, l)| l.to_lowercase().contains(&query).then_some(i))
                .collect()
        };
        self.selected_match = 0;
        self.source = true;
        self.status = if query.is_empty() {
            String::new()
        } else {
            format!("{} matching lines", self.matches.len())
        };
        if let Some(index) = self.matches.first() {
            self.scroll.scroll_to_item(*index, ScrollStrategy::Top);
        }
        cx.notify();
    }
}
impl Render for SourceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::new(self.dark, WorkspaceAccent::Reader);
        let toolbar = ui::row()
            .flex_wrap()
            .p(scaled(12.0))
            .border_b_1()
            .border_color(p.line)
            .child(ui::badge("Read only", p))
            .child(div().w(scaled(190.0)).child(self.search.clone()))
            .child(
                ui::button("find-source", "Find", p, ButtonVariant::Secondary)
                    .on_click(cx.listener(|this, _, _, cx| this.find(cx))),
            )
            .child(
                ui::button("next-match", "Next", p, ButtonVariant::Ghost).on_click(cx.listener(
                    |this, _, _, cx| {
                        if !this.matches.is_empty() {
                            this.selected_match = (this.selected_match + 1) % this.matches.len();
                            this.scroll.scroll_to_item(
                                this.matches[this.selected_match],
                                ScrollStrategy::Top,
                            );
                        }
                        cx.notify();
                    },
                )),
            )
            .child(
                ui::button("source-copy", "Copy text", p, ButtonVariant::Ghost).on_click(
                    cx.listener(|this, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(this.text.to_string()));
                        this.status = "Document text copied.".into();
                        cx.notify();
                    }),
                ),
            )
            .child(
                ui::button("source-outline", "Outline", p, ButtonVariant::Ghost).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.outline = !this.outline;
                        cx.notify();
                    }),
                ),
            )
            .when(self.table.is_some(), |v| {
                v.child(
                    ui::button(
                        "table-mode",
                        if self.source { "Table" } else { "Source" },
                        p,
                        ButtonVariant::Secondary,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.source = !this.source;
                        cx.notify();
                    })),
                )
            });
        let mut content = div().flex().flex_1().min_h_0().min_w_0();
        if self.outline {
            let mut outline = ui::column()
                .p(scaled(12.0))
                .w(scaled(175.0))
                .child(ui::caption("Document outline", p));
            for (index, line) in self
                .lines
                .iter()
                .enumerate()
                .filter(|(_, l)| {
                    l.starts_with('#') || l.starts_with("fn ") || l.starts_with("pub fn ")
                })
                .take(200)
            {
                outline = outline.child(
                    ui::button(
                        ("source-heading", index),
                        line.clone(),
                        p,
                        ButtonVariant::Ghost,
                    )
                    .overflow_hidden()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.source = true;
                        this.scroll.scroll_to_item(index, ScrollStrategy::Top);
                        cx.notify();
                    })),
                );
            }
            content = content.child(
                div()
                    .id("source-outline-scroll")
                    .h_full()
                    .overflow_y_scroll()
                    .child(outline),
            );
        }
        let list = if !self.source && self.table.is_some() {
            let rows = self.table.clone().unwrap_or_default();
            let visible = self.table_visible.clone();
            let header = self.table_header;
            let widths = self.table_widths.clone();
            let total_width = 48.0 + widths.iter().sum::<f32>();
            let owner = cx.weak_entity();
            let heading = if rows.is_empty() {
                div()
            } else {
                table_row(&rows, &widths, header, header, 0, p, owner.clone())
            };
            let metadata = rows
                .iter()
                .take(header)
                .map(|row| ui::caption(row.join(" · "), p))
                .collect::<Vec<_>>();
            let list = uniform_list("table-rows", visible.len(), move |range, _, _| {
                range
                    .map(|item| {
                        table_row(
                            &rows,
                            &widths,
                            header,
                            visible[item],
                            item + 1,
                            p,
                            owner.clone(),
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .track_scroll(self.scroll.clone())
            .flex_1()
            .min_h_0()
            .w_full();
            div()
                .id("csv-horizontal-scroll")
                .overflow_x_scroll()
                .size_full()
                .child(
                    ui::column()
                        .w(scaled(total_width))
                        .min_w_full()
                        .h_full()
                        .gap_0()
                        .when(!metadata.is_empty(), |v| {
                            v.child(
                                div()
                                    .id("csv-metadata-scroll")
                                    .max_h(scaled(110.0))
                                    .overflow_y_scroll()
                                    .p(scaled(8.0))
                                    .children(metadata),
                            )
                        })
                        .child(heading)
                        .child(list),
                )
                .into_any_element()
        } else {
            let lines = self.lines.clone();
            let matches = self.matches.clone();
            let selection = self.selection;
            let language = self.language.clone();
            let owner = cx.weak_entity();
            uniform_list("text-lines", lines.len(), move |range, _, _| {
                range
                    .map(|i| {
                        let selected = selection.and_then(|(a, b)| {
                            let (start, end) = if a <= b { (a, b) } else { (b, a) };
                            (i >= start.0 && i <= end.0).then(|| {
                                (if i == start.0 { start.1 } else { 0 })..(if i == end.0 {
                                    end.1
                                } else {
                                    lines[i].len()
                                })
                            })
                        });
                        let text = StyledText::new(lines[i].clone()).with_highlights(
                            crate::source_highlight::highlights(
                                &lines[i], &language, p.dark, selected,
                            ),
                        );
                        let down_layout = text.layout().clone();
                        let move_layout = down_layout.clone();
                        let down_owner = owner.clone();
                        let move_owner = owner.clone();
                        ui::row()
                            .gap(scaled(16.0))
                            .h(scaled(22.0))
                            .when(matches.binary_search(&i).is_ok(), |r| {
                                r.bg(p.accent.opacity(0.12))
                            })
                            .child(
                                div()
                                    .w(scaled(48.0))
                                    .flex_shrink_0()
                                    .text_right()
                                    .text_color(p.muted)
                                    .child((i + 1).to_string()),
                            )
                            .child(
                                div()
                                    .id(("source-line", i))
                                    .whitespace_nowrap()
                                    .cursor_text()
                                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                        let byte = down_layout
                                            .index_for_position(event.position)
                                            .unwrap_or_else(|offset| offset);
                                        let _ = down_owner.update(cx, |this, cx| {
                                            window.focus(&this.focus);
                                            let point = (i, byte);
                                            let anchor = if event.modifiers.shift {
                                                this.selection.map(|s| s.0).unwrap_or(point)
                                            } else {
                                                point
                                            };
                                            this.selection = Some((anchor, point));
                                            this.selecting = true;
                                            cx.notify();
                                        });
                                    })
                                    .on_mouse_move(move |event, _, cx| {
                                        if !event.dragging() {
                                            return;
                                        }
                                        if let Ok(byte) =
                                            move_layout.index_for_position(event.position)
                                        {
                                            let _ = move_owner.update(cx, |this, cx| {
                                                if this.selecting {
                                                    if let Some((anchor, _)) = this.selection {
                                                        this.selection = Some((anchor, (i, byte)));
                                                        cx.notify();
                                                    }
                                                }
                                            });
                                        }
                                    })
                                    .child(text),
                            )
                    })
                    .collect::<Vec<_>>()
            })
            .track_scroll(self.scroll.clone())
            .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
            .size_full()
            .into_any_element()
        };
        content = content.child(
            div()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .font_family("Menlo")
                .text_size(scaled(12.0))
                .py(scaled(12.0))
                .child(list),
        );
        if self.language.eq_ignore_ascii_case("svg") {
            let image = self.svg.clone();
            content = content.child(
                ui::column()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .p(scaled(12.0))
                    .child(ui::section_header("Preview", p))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .border_1()
                            .border_color(p.line)
                            .rounded(scaled(8.0))
                            .p(scaled(12.0))
                            .bg(if p.dark { rgb(0x242424) } else { rgb(0xffffff) })
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, (), window, _| {
                                        let step = scaled(24.0);
                                        let grid =
                                            if p.dark { rgb(0x303030) } else { rgb(0xededed) };
                                        let mut x = bounds.left();
                                        while x < bounds.right() {
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(x, bounds.top()),
                                                    size(px(0.5), bounds.size.height),
                                                ),
                                                grid,
                                            ));
                                            x += step;
                                        }
                                        let mut y = bounds.top();
                                        while y < bounds.bottom() {
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(bounds.left(), y),
                                                    size(bounds.size.width, px(0.5)),
                                                ),
                                                grid,
                                            ));
                                            y += step;
                                        }
                                        if let Some(image) = image {
                                            let fit = ObjectFit::Contain
                                                .get_bounds(bounds, image.size(0));
                                            let _ = window.paint_image(
                                                fit,
                                                Default::default(),
                                                image,
                                                0,
                                                false,
                                            );
                                        }
                                    },
                                )
                                .size_full(),
                            )
                            .when(self.svg_loading, |v| {
                                v.child(
                                    div()
                                        .absolute()
                                        .top(scaled(12.0))
                                        .left(scaled(12.0))
                                        .child(ui::caption("Loading preview…", p)),
                                )
                            })
                            .children(
                                self.svg_error
                                    .as_ref()
                                    .map(|error| ui::caption(error.clone(), p)),
                            ),
                    ),
            );
        }
        ui::workspace(p)
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if event.dragging() {
                    if let Some((column, start, width)) = this.column_drag {
                        this.table_widths[column] = (width
                            + (f32::from(event.position.x) - start) / 1.25)
                            .clamp(92.0, 520.0);
                        cx.notify();
                    }
                } else {
                    this.column_drag = None;
                }
            }))
            .key_context("SourceView")
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::copy_selection))
            .on_action(cx.listener(Self::select_all))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.selecting = false;
                    this.column_drag = None;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.selecting = false;
                    this.column_drag = None;
                }),
            )
            .child(toolbar)
            .child(content)
            .when(!self.status.is_empty(), |v| {
                v.child(
                    div()
                        .px(scaled(16.0))
                        .py(scaled(6.0))
                        .child(ui::caption(self.status.clone(), p)),
                )
            })
    }
}

fn table_row(
    rows: &[Vec<String>],
    widths: &[f32],
    header: usize,
    i: usize,
    item: usize,
    p: Palette,
    owner: WeakEntity<SourceView>,
) -> Div {
    let mut row = ui::row()
        .gap_0()
        .h(scaled(30.0))
        .bg(if item == 0 {
            p.surface
        } else if item % 2 == 0 {
            p.hover
        } else {
            p.canvas
        })
        .child(
            div()
                .w(scaled(48.0))
                .flex_shrink_0()
                .px(scaled(8.0))
                .text_color(p.muted)
                .child(if item == 0 {
                    "#".into()
                } else {
                    (i - header).to_string()
                }),
        );
    for (column, width) in widths.iter().copied().enumerate() {
        let value = rows[i].get(column).cloned().unwrap_or_default();
        let value = if item == 0 && value.trim().is_empty() {
            format!("Column {}", column + 1)
        } else {
            value
        };
        let mut cell = div()
            .relative()
            .w(scaled(width))
            .flex_shrink_0()
            .h_full()
            .px(scaled(8.0))
            .border_l_1()
            .border_color(p.line)
            .overflow_hidden()
            .whitespace_nowrap()
            .when(item == 0, |v| v.font_weight(FontWeight::SEMIBOLD))
            .child(value.clone());
        if item == 0 {
            let owner = owner.clone();
            cell = cell.child(
                div()
                    .id(("table-resize", column))
                    .absolute()
                    .right_0()
                    .top_0()
                    .bottom_0()
                    .w(scaled(7.0))
                    .cursor_col_resize()
                    .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                        let _ = owner.update(cx, |this, _| {
                            this.column_drag = Some((column, f32::from(event.position.x), width))
                        });
                    }),
            );
        } else {
            let owner = owner.clone();
            cell = cell.on_mouse_down(MouseButton::Left, move |event, _, cx| {
                if event.click_count == 2 {
                    cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                    let _ = owner.update(cx, |this, cx| {
                        this.status = "Cell copied.".into();
                        cx.notify();
                    });
                }
            });
        }
        row = row.child(cell);
    }
    row.border_b_1().border_color(p.line)
}
