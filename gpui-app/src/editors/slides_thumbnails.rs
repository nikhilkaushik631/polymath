// Original Normal-view thumbnail pane, ui-egui/thumbs.rs. MIT OR Apache-2.0.
// Keeps the retained engine selection, sections and undo semantics.
#[derive(Clone, Debug, PartialEq, Eq)]
enum SlideThumbnailRow {
    Section(usize),
    Slide(usize),
    New,
}
struct SlideThumbnailPane {
    width: f32,
    bounds: Bounds<Pixels>,
    viewport_height: f32,
    rows: Vec<SlideThumbnailRow>,
    list: ListState,
    rects: std::collections::BTreeMap<usize, Bounds<Pixels>>,
    drag: Option<(usize, Point<Pixels>)>,
    drop: Option<usize>,
    resize: Option<(f32, f32)>,
    current: Option<deckcraft_engine::model::SlideId>,
}
impl Default for SlideThumbnailPane {
    fn default() -> Self {
        Self {
            width: 160.,
            bounds: Bounds::default(),
            viewport_height: 0.,
            rows: vec![],
            list: ListState::new(0, ListAlignment::Top, scaled(150.)),
            rects: Default::default(),
            drag: None,
            drop: None,
            resize: None,
            current: None,
        }
    }
}
fn slide_thumbnail_rows(doc: &deckcraft_engine::model::Presentation) -> Vec<SlideThumbnailRow> {
    let mut indices = HashMap::new();
    for (index, slide) in doc.slides.iter().enumerate() {
        indices.entry(slide.id).or_insert(index);
    }
    let mut starts = HashMap::new();
    for (section, value) in doc.sections.iter().enumerate() {
        if let Some(index) = value.slides.first().and_then(|id| indices.get(id)) {
            starts.entry(*index).or_insert(section);
        }
    }
    let mut rows = Vec::new();
    for index in 0..doc.slides.len() {
        if let Some(section) = starts.get(&index) {
            rows.push(SlideThumbnailRow::Section(*section));
        }
        rows.push(SlideThumbnailRow::Slide(index));
    }
    rows.push(SlideThumbnailRow::New);
    rows
}
impl EditorView {
    fn select_slide_thumbnail(
        &mut self,
        index: usize,
        event: &MouseDownEvent,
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
        let Some(slide) = state.doc.slides.get(index) else {
            return;
        };
        let id = slide.id;
        let current = state.selection.slide;
        let ids = state
            .doc
            .slides
            .iter()
            .skip(current.min(index))
            .take(current.abs_diff(index) + 1)
            .map(|s| s.id)
            .collect::<Vec<_>>();
        window.focus(&self.writer_focus);
        self.slides_ui.thumb_pane.drag = Some((index, event.position));
        self.slides_ui.thumb_pane.drop = None;
        if event.modifiers.platform || event.modifiers.control {
            self.command("slide.selectSlides", json!({"ids":[id],"add":true}), cx);
        } else if event.modifiers.shift {
            self.command("slide.selectSlides", json!({"ids":ids}), cx);
            self.command("slide.go", json!({"index":index}), cx);
            self.command("slide.selectSlides", json!({"ids":ids}), cx);
        } else {
            self.command("slide.go", json!({"index":index}), cx);
        }
        if event.click_count >= 2 {
            self.slides_ui.thumb_pane.drag = None;
            self.start_slides_show(true, false, window, cx);
        }
    }
    fn slide_thumbnail_context(
        &mut self,
        index: usize,
        position: Point<Pixels>,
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
        let selected = state.selection.slide == index
            || state
                .doc
                .slides
                .get(index)
                .is_some_and(|s| state.selection.slides.contains(&s.id));
        if !selected {
            self.command("slide.go", json!({"index":index}), cx);
        }
        let Engine::Slides(editor) = &self.engine else {
            return;
        };
        let Some(state) = editor.session.active() else {
            return;
        };
        let hidden = state.doc.slides.get(index).is_some_and(|s| s.hidden);
        let mut items = [
            ("Cut", "edit.cut"),
            ("Copy", "edit.copy"),
            ("Paste", "edit.paste"),
        ]
        .into_iter()
        .map(|(label, command)| {
            let mut item = SlideContextItem::action(label, command);
            item.params = json!({"scope":"slides"});
            item
        })
        .collect::<Vec<_>>();
        items.extend([
            SlideContextItem::action("", ""),
            SlideContextItem::action("New Slide", "slide.new"),
            SlideContextItem::action("Duplicate Slide", "slide.duplicate"),
            SlideContextItem::action("Delete Slide", "slide.delete"),
            SlideContextItem::action("", ""),
            SlideContextItem {
                label: "Add Section".into(),
                command: "section.add",
                params: json!({"at":index}),
                children: vec![],
            },
            SlideContextItem {
                label: "Layout".into(),
                command: "",
                params: Value::Null,
                children: state
                    .doc
                    .masters
                    .first()
                    .map(|m| {
                        m.layouts
                            .iter()
                            .map(|l| SlideContextItem {
                                label: l.name.clone(),
                                command: "slide.layout",
                                params: json!({"layout":l.id}),
                                children: vec![],
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            },
            SlideContextItem::action("Reset Slide", "slide.reset"),
            SlideContextItem::action("Format Background…", "context.background"),
            SlideContextItem {
                label: if hidden { "Show Slide" } else { "Hide Slide" }.into(),
                command: "slide.hide",
                params: json!({"index":index}),
                children: vec![],
            },
        ]);
        self.slides_ui.context_menu = Some(SlideContextMenu {
            position,
            items,
            submenu: None,
        });
        cx.notify();
    }
    fn slide_section_context(
        &mut self,
        index: usize,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let items = [
            (
                "Rename Section…",
                "context.renameSection",
                json!({"index":index}),
            ),
            ("Remove Section", "section.remove", json!({"index":index})),
            (
                "Remove Section & Slides",
                "section.remove",
                json!({"index":index,"slides":true}),
            ),
            (
                "Move Section Up",
                "section.move",
                json!({"index":index,"to":index.saturating_sub(1)}),
            ),
            (
                "Move Section Down",
                "section.move",
                json!({"index":index,"to":index+1}),
            ),
        ]
        .into_iter()
        .map(|(label, command, params)| SlideContextItem {
            label: label.into(),
            command,
            params,
            children: vec![],
        })
        .collect();
        self.slides_ui.context_menu = Some(SlideContextMenu {
            position,
            items,
            submenu: None,
        });
        cx.notify();
    }
    fn slides_thumbnail_pane(
        &mut self,
        doc: Arc<deckcraft_engine::model::Presentation>,
        current: usize,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = slide_thumbnail_rows(&doc);
        let pane = &mut self.slides_ui.thumb_pane;
        if rows != pane.rows {
            let offset = pane.list.logical_scroll_top();
            pane.list.reset(rows.len());
            pane.list.scroll_to(offset);
            pane.rows = rows.clone();
        }
        let current_id = doc.slides.get(current).map(|s| s.id);
        if pane.current != current_id {
            if let Some(row) = rows
                .iter()
                .position(|row| *row == SlideThumbnailRow::Slide(current))
            {
                pane.list.scroll_to_reveal_item(row);
            }
            pane.current = current_id;
        }
        let width = pane.width;
        let image_width = (width - 40.).max(60.);
        let image_height =
            image_width * (doc.slide_size.height / doc.slide_size.width.max(1.)) as f32;
        let first = pane.list.logical_scroll_top().item_ix;
        let mut height = 0.;
        let mut visible = vec![];
        for row in rows.iter().skip(first) {
            height += match row {
                SlideThumbnailRow::Slide(index) => {
                    visible.push(*index);
                    image_height + 16.
                }
                SlideThumbnailRow::Section(_) => 26.,
                SlideThumbnailRow::New => 40.,
            };
            if height > f32::from(window.viewport_size().height) / f32::from(scaled(1.)) + 150. {
                break;
            }
        }
        if let (Some(first), Some(last)) = (visible.first(), visible.last()) {
            self.slides_ui.visible_thumbnails = *first..last + 1;
        }
        pane.rects.clear();
        let list_state = pane.list.clone();
        let scroll_owner = cx.weak_entity();
        list_state.set_scroll_handler(move |_, _, cx| {
            let _ = scroll_owner.update(cx, |_, cx| cx.notify());
        });
        let multi = match &self.engine {
            Engine::Slides(e) => e
                .session
                .active()
                .map(|s| s.selection.slides.clone())
                .unwrap_or_default(),
            _ => vec![],
        };
        let thumbnails = self.slides_ui.thumbnails.clone();
        let owner = cx.weak_entity();
        let row_owner = owner.clone();
        let count = doc.slides.len();
        let list = list(list_state, move |row, _, cx| {
            let owner = row_owner.clone();
            match rows.get(row) {
                Some(SlideThumbnailRow::Section(index)) => {
                    let index = *index;
                    let label = doc
                        .sections
                        .get(index)
                        .map(|s| format!("{}  ({})", s.name, s.slides.len()))
                        .unwrap_or_default();
                    ui::row()
                        .id(("slide-section", index))
                        .h(scaled(26.))
                        .gap(scaled(7.))
                        .px(scaled(10.))
                        .child(slides_icon("chevron-right", p.muted, 8.))
                        .child(ui::caption(label, p))
                        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            let _ = owner.update(cx, |this, cx| {
                                window.focus(&this.writer_focus);
                                this.slide_section_context(index, event.position, cx)
                            });
                            cx.stop_propagation();
                        })
                        .into_any_element()
                }
                Some(SlideThumbnailRow::Slide(index)) => {
                    let index = *index;
                    let slide = &doc.slides[index];
                    let image = thumbnails.get(&index).cloned();
                    let selected = index == current || multi.contains(&slide.id);
                    let hidden = slide.hidden;
                    let animated = !slide.animations.is_empty()
                        || slide.transition.as_ref().is_some_and(|t| t.kind != "none");
                    let measured = owner.clone();
                    let down = owner.clone();
                    let keyboard = owner.clone();
                    div()
                        .id(("slide-thumb", index))
                        .tab_index(0)
                        .focus(move |style| style.bg(p.hover))
                        .relative()
                        .h(scaled(image_height + 16.))
                        .w_full()
                        .cursor_pointer()
                        .child(
                            div()
                                .absolute()
                                .left(scaled(5.))
                                .top(scaled(8.))
                                .w(scaled(18.))
                                .text_center()
                                .text_size(scaled(12.))
                                .text_color(if selected { p.ink } else { p.muted })
                                .when(hidden, |d| d.line_through())
                                .child((index + 1).to_string()),
                        )
                        .when(animated, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .left(scaled(9.))
                                    .top(scaled(28.))
                                    .text_size(scaled(10.))
                                    .text_color(p.muted)
                                    .child("★"),
                            )
                        })
                        .child(
                            div()
                                .absolute()
                                .left(scaled(30.))
                                .top(scaled(6.))
                                .w(scaled(image_width))
                                .h(scaled(image_height))
                                .bg(white())
                                .border_2()
                                .border_color(if selected { p.accent } else { p.line })
                                .child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, (), window, _| {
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
                                    .size_full()
                                    .when(hidden, |image| image.opacity(0.55)),
                                ),
                        )
                        .child(
                            canvas(
                                move |bounds, _, cx| {
                                    let _ = measured.update(cx, |this, _| {
                                        this.slides_ui.thumb_pane.rects.insert(index, bounds);
                                    });
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            let _ = down.update(cx, |this, cx| {
                                this.select_slide_thumbnail(index, event, window, cx)
                            });
                        })
                        .on_click(move |event, window, cx| {
                            if matches!(event, ClickEvent::Keyboard(_)) {
                                let _ = keyboard.update(cx, |this, cx| {
                                    if this.flush_slides_view(cx) && this.flush_slides_notes(cx) {
                                        this.command("slide.go", json!({"index":index}), cx);
                                        window.focus(&this.writer_focus);
                                    }
                                });
                            }
                        })
                        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            let _ = owner.update(cx, |this, cx| {
                                window.focus(&this.writer_focus);
                                this.slide_thumbnail_context(index, event.position, cx)
                            });
                            cx.stop_propagation();
                        })
                        .into_any_element()
                }
                _ => div()
                    .id("slide-thumbnail-new")
                    .tab_index(0)
                    .focus(move |style| style.text_color(p.muted))
                    .h(scaled(40.))
                    .w_full()
                    .flex()
                    .justify_center()
                    .items_center()
                    .text_size(scaled(12.))
                    .text_color(p.muted.opacity(0.))
                    .hover(move |d| d.text_color(p.muted))
                    .cursor_pointer()
                    .child("+ New Slide")
                    .on_click(move |_, _, cx| {
                        let _ =
                            owner.update(cx, |this, cx| this.command("slide.new", json!({}), cx));
                    })
                    .into_any_element(),
            }
        })
        .flex_1()
        .min_h_0()
        .w_full();
        let measured = owner.clone();
        div()
            .relative()
            .w(scaled(width))
            .h_full()
            .flex_shrink_0()
            .bg(p.surface)
            .border_r_1()
            .border_color(p.line)
            .flex()
            .flex_col()
            .child(
                button("slides-collapse-thumbnails", "", p, ButtonVariant::Ghost)
                    .w(scaled(28.))
                    .h(scaled(28.))
                    .p_0()
                    .child(slides_icon("chevron-left", p.muted, 18.))
                    .tooltip(move |_, cx| ui::tooltip("Hide slide thumbnails", p, cx))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.slides_ui.show_thumbnails = false;
                        cx.notify();
                    })),
            )
            .child(list)
            .child(
                div()
                    .id("slide-thumbnail-divider")
                    .absolute()
                    .right_0()
                    .top_0()
                    .bottom_0()
                    .w(scaled(5.))
                    .cursor_col_resize()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            this.slides_ui.thumb_pane.resize = Some((
                                f32::from(event.position.x),
                                this.slides_ui.thumb_pane.width,
                            ));
                            cx.stop_propagation();
                        }),
                    ),
            )
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let _ = measured.update(cx, |this, _| {
                            this.slides_ui.thumb_pane.bounds = bounds;
                            this.slides_ui.thumb_pane.viewport_height =
                                f32::from(window.viewport_size().height);
                        });
                    },
                    move |_, (), window, cx| {
                        let _ = owner.update(cx, |this, _| {
                            let pane = &this.slides_ui.thumb_pane;
                            if let Some(edge) = pane.drop {
                                if let Some((_, rect)) = pane
                                    .rects
                                    .get_key_value(&edge)
                                    .or_else(|| pane.rects.last_key_value())
                                {
                                    let y = if pane.rects.contains_key(&edge) {
                                        rect.top() + scaled(2.)
                                    } else {
                                        rect.bottom()
                                    };
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(rect.left() + scaled(26.), y),
                                            size(
                                                (rect.size.width - scaled(26.)).max(px(1.)),
                                                scaled(2.),
                                            ),
                                        ),
                                        p.accent,
                                    ));
                                }
                            }
                        });
                        let moved = owner.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase != DispatchPhase::Capture {
                                return;
                            }
                            let _ = moved.update(cx, |this, cx| {
                                let pane = &mut this.slides_ui.thumb_pane;
                                if let Some((start, width)) = pane.resize {
                                    let width = (width
                                        + (f32::from(event.position.x) - start)
                                            / f32::from(scaled(1.)))
                                    .clamp(150., 420.);
                                    if pane.width != width {
                                        pane.width = width;
                                        let offset = pane.list.logical_scroll_top();
                                        pane.list.reset(pane.rows.len());
                                        pane.list.scroll_to(offset);
                                        cx.notify();
                                    }
                                    return;
                                }
                                let Some((_, start)) = pane.drag else {
                                    return;
                                };
                                if (event.position.x - start.x).abs()
                                    + (event.position.y - start.y).abs()
                                    < scaled(3.)
                                {
                                    return;
                                }
                                let to = pane
                                    .rects
                                    .iter()
                                    .find(|(_, r)| event.position.y < r.center().y)
                                    .map(|(i, _)| *i)
                                    .unwrap_or_else(|| {
                                        pane.rects
                                            .last_key_value()
                                            .map(|(i, _)| i + 1)
                                            .unwrap_or(count)
                                    });
                                if pane.drop != Some(to) {
                                    pane.drop = Some(to);
                                    cx.notify();
                                }
                            });
                        });
                        let released = owner.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase != DispatchPhase::Capture || event.button != MouseButton::Left
                            {
                                return;
                            }
                            let _ = released.update(cx, |this, cx| {
                                let pane = &mut this.slides_ui.thumb_pane;
                                pane.resize = None;
                                let drag = pane.drag.take();
                                let edge = pane.drop.take();
                                if let (Some((from, _)), Some(edge)) = (drag, edge) {
                                    if let Some(to) = sorter_destination(from, edge) {
                                        this.command(
                                            "slide.move",
                                            json!({"from":from,"to":to}),
                                            cx,
                                        );
                                    }
                                    cx.notify();
                                }
                            });
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    }
}

impl EditorView {
    fn slides_thumbnail_inspect(&self) -> Value {
        let pane = &self.slides_ui.thumb_pane;
        json!({"visible":self.slides_ui.show_thumbnails,"width":pane.width,"viewportHeight":pane.viewport_height,"bounds":[f32::from(pane.bounds.left()),f32::from(pane.bounds.top()),f32::from(pane.bounds.size.width),f32::from(pane.bounds.size.height)],
            "rows":pane.rects.iter().map(|(index,b)|json!({"index":index,"bounds":[f32::from(b.left()),f32::from(b.top()),f32::from(b.size.width),f32::from(b.size.height)]})).collect::<Vec<_>>()})
    }
}
