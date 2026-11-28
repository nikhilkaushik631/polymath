//! Original Smart Album rule creation/editing, with atomic name-and-rules submission.
use super::smart_state::SmartDialog;
use super::*;
use lightcraft_engine::catalog::{AlbumId, RuleSet};

impl ImagesView {
    pub(super) fn open_smart_dialog(
        &mut self,
        id: Option<u64>,
        parent: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        if self.importing || self.processing {
            return;
        }
        let album = id
            .and_then(|id| self.editor.session.catalog.album(AlbumId(id)))
            .filter(|album| album.is_smart());
        let mut rules = match album {
            Some(album) => album
                .smart
                .as_ref()
                .and_then(|filter| filter.rule_set.clone())
                .unwrap_or_default(),
            None => RuleSet {
                rules: vec![smart_rules::new_rule()],
                ..Default::default()
            },
        };
        rules.upgrade();
        let name = album.map(|album| album.name.clone()).unwrap_or_default();
        self.smart_dialog = Some(SmartDialog {
            id: album.map(|album| album.id.0),
            parent,
            name: cx.new(|cx| TextInput::new(&name, self.dark, cx)),
            rules,
            inputs: BTreeMap::new(),
            subscriptions: vec![],
            picker: None,
            date_view: None,
            focus: cx.focus_handle(),
            needs_focus: true,
            submit_requested: false,
            name_subscription: None,
            error: String::new(),
            cache: None,
        });
        self.album_dialog = None;
        self.organization.context = None;
        self.menu = None;
        cx.notify();
    }
    fn submit_smart_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.smart_dialog else {
            return;
        };
        dialog.submit_requested = false;
        let rules = dialog.read_rules(cx);
        if let Some(problem) = rules
            .check_for(&self.editor.session.catalog, dialog.id.map(AlbumId))
            .first()
        {
            dialog.error = problem.to_string();
            cx.notify();
            return;
        }
        let name = dialog.name.read(cx).text().trim();
        let name = if name.is_empty() { "Smart Album" } else { name }.to_owned();
        let (command, params) = if let Some(id) = dialog.id {
            (
                "album.setRules",
                json!({"id":id,"name":name,"replace":true,"rules":{"ruleSet":rules}}),
            )
        } else {
            (
                "album.createSmart",
                json!({"name":name,"parent":dialog.parent,"rules":{"ruleSet":rules}}),
            )
        };
        match self.editor.command(command, params) {
            Ok(result) => {
                let id = dialog
                    .id
                    .or_else(|| result.get("id").and_then(Value::as_u64));
                self.smart_dialog = None;
                self.organization.cache_revision = None;
                if let Some(id) = id {
                    self.choose_library_target(organization::LibraryTarget::Album(id), cx);
                }
                self.status.clear();
                window.focus(&self.focus);
            }
            Err(error) => {
                if let Some(dialog) = &mut self.smart_dialog {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn smart_dialog_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self
            .smart_dialog
            .as_ref()
            .is_some_and(|dialog| dialog.submit_requested)
        {
            self.submit_smart_dialog(window, cx);
        }
        let dialog = self.smart_dialog.as_mut()?;
        if dialog.needs_focus {
            dialog.needs_focus = false;
            window.focus(&dialog.name.read(cx).focus_handle(cx));
            dialog.name_subscription = Some(cx.subscribe_in(
                &dialog.name,
                window,
                |this, _, _: &crate::editors::input::Submitted, window, cx| {
                    this.submit_smart_dialog(window, cx)
                },
            ));
        }
        dialog.ensure_inputs(self.dark, cx);
        let (problems, count) = dialog.evaluate(
            &self.editor.session.catalog,
            (self.editor.session.clock)(),
            cx,
        );
        let rules = dialog.read_rules(cx);
        let focus = dialog.focus.clone();
        let name = dialog.name.clone();
        let error = dialog.error.clone();
        let title = if dialog.id.is_some() {
            "Edit Smart Album"
        } else {
            "New Smart Album"
        };
        let p = Palette::new(self.dark, WorkspaceAccent::Images);
        let rows = self.smart_group(&rules, &[], &problems, p, cx);
        let picker = self.smart_choices(p, cx);
        let valid = problems.is_empty();
        let width =
            (f32::from(window.viewport_size().width) - 32.).clamp(240., f32::from(scaled(760.)));
        let height = (f32::from(window.viewport_size().height) - 72.).max(160.);
        let footer = if valid {
            format!(
                "{count} photo{} match · updates automatically as photos change",
                if count == 1 { "" } else { "s" }
            )
        } else {
            "Fix the marked rules to save this album.".into()
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.2))
                .key_context("ImagesSmartDialog")
                .tab_group()
                .track_focus(&focus)
                .on_action(cx.listener(|this, _: &ImageCancelSmartAlbum, window, cx| {
                    if let Some(dialog) = &mut this.smart_dialog
                        && dialog.picker.take().is_some()
                    {
                        cx.notify();
                    } else {
                        this.smart_dialog = None;
                        window.focus(&this.focus);
                        cx.notify();
                    }
                }))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" => {
                            if let Some(dialog) = &mut this.smart_dialog
                                && dialog.picker.take().is_some()
                            {
                                cx.notify();
                            } else {
                                this.smart_dialog = None;
                                window.focus(&this.focus);
                                cx.notify();
                            }
                        }
                        "enter" => this.submit_smart_dialog(window, cx),
                        _ => return,
                    }
                    cx.stop_propagation();
                }))
                .child(
                    components::column()
                        .w(px(width))
                        .max_h(px(height))
                        .min_h_0()
                        .p(scaled(16.))
                        .gap(scaled(12.))
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .rounded(scaled(6.))
                        .shadow_lg()
                        .child(div().text_size(scaled(18.)).child(title))
                        .child(
                            components::row()
                                .gap(scaled(8.))
                                .child("Name")
                                .child(div().flex_1().min_w_0().child(name)),
                        )
                        .child(
                            div()
                                .id("images-smart-rules")
                                .min_h_0()
                                .max_h(scaled(360.))
                                .overflow_y_scroll()
                                .child(rows),
                        )
                        .children(picker)
                        .child(
                            div()
                                .text_size(scaled(10.))
                                .text_color(if valid { p.muted } else { p.danger })
                                .child(footer),
                        )
                        .when(!error.is_empty(), |body| {
                            body.child(div().text_color(p.danger).child(error))
                        })
                        .child(
                            components::row()
                                .flex_shrink_0()
                                .justify_end()
                                .gap(scaled(8.))
                                .child(
                                    button(
                                        "image-smart-cancel",
                                        "Cancel",
                                        p,
                                        ButtonVariant::Secondary,
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| {
                                            this.smart_dialog = None;
                                            window.focus(&this.focus);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    button("image-smart-save", "Save", p, ButtonVariant::Primary)
                                        .when(!valid, |button| button.opacity(0.45))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.submit_smart_dialog(window, cx)
                                        })),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }
}
