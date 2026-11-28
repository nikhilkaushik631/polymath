//! Original all/any/none groups, field/operator/value rows and rule validation.
use super::smart_state::Picker;
use super::*;
use lightcraft_engine::catalog::rules::{FIELDS, Kind, Problem, field_kind, field_label, ops_for};
use lightcraft_engine::catalog::{Match, Rule, RuleSet};

fn rule_button(
    id: String,
    label: impl Into<SharedString>,
    p: Palette,
    variant: ButtonVariant,
) -> Stateful<Div> {
    components::button(SharedString::from(id), label, p, variant)
}

fn path_id(path: &[usize]) -> String {
    path.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join("-")
}
fn mode_label(mode: Match) -> &'static str {
    match mode {
        Match::All => "all",
        Match::Any => "any",
        Match::None => "none",
    }
}
impl ImagesView {
    fn smart_edit(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut RuleSet)) {
        if let Some(dialog) = &mut self.smart_dialog {
            dialog.commit_inputs(cx);
            edit(&mut dialog.rules);
            dialog.picker = None;
        }
        cx.notify();
    }
    fn smart_picker(
        &self,
        id: String,
        label: String,
        picker: Picker,
        p: Palette,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        rule_button(id, format!("{label} ▾"), p, ButtonVariant::Secondary)
            .min_w_0()
            .justify_start()
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(dialog) = &mut this.smart_dialog {
                    dialog.picker = if dialog.picker.as_ref() == Some(&picker) {
                        None
                    } else {
                        Some(picker.clone())
                    };
                }
                cx.notify();
            }))
    }
    pub(super) fn smart_group(
        &self,
        group: &RuleSet,
        path: &[usize],
        problems: &[Problem],
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let key = path_id(path);
        let mut header = components::row()
            .gap(scaled(6.))
            .flex_wrap()
            .child("Match")
            .child(self.smart_picker(
                format!("smart-match-{key}"),
                mode_label(group.mode).into(),
                Picker::Mode(path.to_vec()),
                p,
                cx,
            ))
            .child("of the following rules:")
            .child(div().flex_1());
        let add_path = path.to_vec();
        header = header.child(
            rule_button(format!("smart-add-{key}"), "+", p, ButtonVariant::Ghost)
                .tooltip(move |_, cx| components::tooltip("Add Rule", p, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let path = add_path.clone();
                    this.smart_edit(cx, move |rules| {
                        if let Some(group) = smart_rules::group_mut(rules, &path) {
                            group.rules.push(smart_rules::new_rule());
                        }
                    });
                })),
        );
        if path.len() < 3 {
            let add_path = path.to_vec();
            header = header.child(
                rule_button(
                    format!("smart-group-{key}"),
                    "Add Group",
                    p,
                    ButtonVariant::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let path = add_path.clone();
                    this.smart_edit(cx, move |rules| {
                        if let Some(group) = smart_rules::group_mut(rules, &path) {
                            group.rules.push(Rule::Group {
                                group: RuleSet {
                                    mode: Match::All,
                                    rules: vec![smart_rules::new_rule()],
                                },
                            });
                        }
                    });
                })),
            );
        }
        let mut body = components::column().gap(scaled(8.)).child(header);
        for (index, rule) in group.rules.iter().enumerate() {
            let mut path = path.to_vec();
            path.push(index);
            let key = path_id(&path);
            let remove_path = path.clone();
            let remove = rule_button(format!("smart-remove-{key}"), "−", p, ButtonVariant::Ghost)
                .tooltip(move |_, cx| components::tooltip("Remove Rule", p, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let path = remove_path.clone();
                    this.smart_edit(cx, move |rules| {
                        if let Some((&index, parent)) = path.split_last()
                            && let Some(group) = smart_rules::group_mut(rules, parent)
                            && index < group.rules.len()
                        {
                            group.rules.remove(index);
                        }
                    });
                }));
            let mut row = components::row().gap(scaled(6.)).items_start();
            match rule {
                Rule::Group { group } => {
                    row = row
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .border_l_1()
                                .border_color(p.line)
                                .pl(scaled(12.))
                                .child(self.smart_group(group, &path, problems, p, cx)),
                        )
                        .child(remove);
                }
                Rule::Field { field, op, value } => {
                    let kind = field_kind(field).unwrap_or(Kind::Text);
                    let operator = ops_for(kind)
                        .iter()
                        .find(|item| item.0 == op)
                        .map(|item| item.1)
                        .unwrap_or(op);
                    let mut fields = components::row()
                        .flex_1()
                        .min_w_0()
                        .gap(scaled(6.))
                        .flex_wrap()
                        .child(self.smart_picker(
                            format!("smart-field-{key}"),
                            field_label(field).unwrap_or(field).into(),
                            Picker::Field(path.clone()),
                            p,
                            cx,
                        ))
                        .child(self.smart_picker(
                            format!("smart-op-{key}"),
                            operator.into(),
                            Picker::Operator(path.clone()),
                            p,
                            cx,
                        ));
                    if !matches!(op.as_str(), "isEmpty" | "isNotEmpty") {
                        match kind {
                            Kind::Choice(choices) => {
                                let label = choices
                                    .iter()
                                    .find(|choice| Some(choice.0) == value.as_str())
                                    .map(|choice| choice.1)
                                    .unwrap_or("Choose…");
                                fields = fields.child(self.smart_picker(
                                    format!("smart-value-{key}"),
                                    label.into(),
                                    Picker::Value(path.clone()),
                                    p,
                                    cx,
                                ));
                            }
                            Kind::Bool => {
                                fields = fields.child(
                                    self.smart_picker(
                                        format!("smart-value-{key}"),
                                        if lightcraft_engine::catalog::rules::bool_value(value)
                                            .unwrap_or(false)
                                        {
                                            "Yes"
                                        } else {
                                            "No"
                                        }
                                        .into(),
                                        Picker::Value(path.clone()),
                                        p,
                                        cx,
                                    ),
                                )
                            }
                            Kind::Album => {
                                let album = lightcraft_engine::catalog::rules::album_rule_id(value)
                                    .and_then(|id| self.editor.session.catalog.album(id));
                                fields = fields.child(
                                    self.smart_picker(
                                        format!("smart-value-{key}"),
                                        album
                                            .map(|album| album.name.clone())
                                            .unwrap_or_else(|| "Choose an album…".into()),
                                        Picker::Value(path.clone()),
                                        p,
                                        cx,
                                    ),
                                );
                            }
                            _ => {
                                if let Some(inputs) = self
                                    .smart_dialog
                                    .as_ref()
                                    .and_then(|dialog| dialog.inputs.get(&path))
                                {
                                    for (index, input) in inputs.iter().enumerate() {
                                        if index > 0 {
                                            fields =
                                                fields.child(div().pt(scaled(7.)).child("and"));
                                        }
                                        fields = fields.child(
                                            div()
                                                .w(scaled(
                                                    if kind == Kind::Text || kind == Kind::Keywords
                                                    {
                                                        180.
                                                    } else {
                                                        110.
                                                    },
                                                ))
                                                .min_w(scaled(70.))
                                                .child(input.clone()),
                                        );
                                        if kind == Kind::Date
                                            && !matches!(op.as_str(), "inLast" | "notInLast")
                                        {
                                            let date_path = path.clone();
                                            fields = fields.child(
                                                rule_button(
                                                    format!("smart-date-{key}-{index}"),
                                                    "▦",
                                                    p,
                                                    ButtonVariant::Ghost,
                                                )
                                                .tooltip(move |_, cx| {
                                                    components::tooltip("Choose date", p, cx)
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.open_smart_date(
                                                        date_path.clone(),
                                                        index,
                                                        cx,
                                                    )
                                                })),
                                            );
                                        }
                                    }
                                }
                                if matches!(op.as_str(), "inLast" | "notInLast") {
                                    fields = fields.child(
                                        self.smart_picker(
                                            format!("smart-unit-{key}"),
                                            value
                                                .get("unit")
                                                .and_then(Value::as_str)
                                                .unwrap_or("days")
                                                .into(),
                                            Picker::Unit(path.clone()),
                                            p,
                                            cx,
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    row = row.child(fields).child(remove);
                }
            }
            let mut entry = components::column().gap(scaled(3.)).child(row);
            for problem in problems.iter().filter(|problem| problem.path == path) {
                entry = entry.child(
                    div()
                        .text_size(scaled(10.))
                        .text_color(p.danger)
                        .child(problem.message.clone()),
                );
            }
            body = body.child(entry);
        }
        body
    }
    pub(super) fn smart_choices(&self, p: Palette, cx: &Context<Self>) -> Option<AnyElement> {
        let dialog = self.smart_dialog.as_ref()?;
        let picker = dialog.picker.clone()?;
        if let Picker::Date(path, index) = &picker {
            return self.smart_date_choices(path, *index, p, cx);
        }
        let rules = dialog.read_rules(cx);
        let path = match &picker {
            Picker::Mode(path)
            | Picker::Field(path)
            | Picker::Operator(path)
            | Picker::Value(path)
            | Picker::Unit(path)
            | Picker::Date(path, _) => path,
        };
        let mut working = rules.clone();
        let rule = smart_rules::rule_mut(&mut working, path);
        let field = match rule {
            Some(Rule::Field { field, .. }) => field.clone(),
            _ => String::new(),
        };
        let options: Vec<(Value, String)> = match &picker {
            Picker::Mode(_) => [("all", "all"), ("any", "any"), ("none", "none")]
                .into_iter()
                .map(|(value, label)| (json!(value), label.into()))
                .collect(),
            Picker::Field(_) => FIELDS
                .iter()
                .map(|(id, label, _)| {
                    (
                        json!(id),
                        lightcraft_engine::catalog::rules::field_group(id)
                            .map(|group| format!("{group} › {label}"))
                            .unwrap_or_else(|| (*label).into()),
                    )
                })
                .collect(),
            Picker::Operator(_) => ops_for(field_kind(&field).unwrap_or(Kind::Text))
                .iter()
                .map(|(id, label)| (json!(id), (*label).into()))
                .collect(),
            Picker::Unit(_) => ["days", "weeks", "months", "years"]
                .into_iter()
                .map(|unit| (json!(unit), unit.into()))
                .collect(),
            Picker::Date(_, _) => vec![],
            Picker::Value(_) => match field_kind(&field) {
                Some(Kind::Choice(choices)) => choices
                    .iter()
                    .map(|(id, label)| (json!(id), (*label).into()))
                    .collect(),
                Some(Kind::Bool) => vec![(json!(true), "Yes".into()), (json!(false), "No".into())],
                Some(Kind::Album) => self
                    .editor
                    .session
                    .catalog
                    .albums()
                    .filter(|album| !album.folder)
                    .map(|album| (json!(album.id.0), album.name.clone()))
                    .collect(),
                _ => vec![],
            },
        };
        Some(
            components::column()
                .p(scaled(8.))
                .gap(scaled(3.))
                .border_1()
                .border_color(p.line)
                .rounded(scaled(4.))
                .child(
                    div()
                        .text_color(p.muted)
                        .text_size(scaled(10.))
                        .child("Choose a value"),
                )
                .child(
                    div()
                        .id("smart-rule-options")
                        .max_h(scaled(220.))
                        .overflow_y_scroll()
                        .child(
                            components::column().children(options.into_iter().enumerate().map(
                                |(index, (value, label))| {
                                    let choice = picker.clone();
                                    let unavailable = if matches!(choice, Picker::Value(_)) && field_kind(&field) == Some(Kind::Album) {
                                        let mut candidate = rules.clone();
                                        if let Some(Rule::Field { value: target, .. }) = smart_rules::rule_mut(&mut candidate, path) { *target = value.clone(); }
                                        candidate.check_for(&self.editor.session.catalog, dialog.id.map(lightcraft_engine::catalog::AlbumId)).iter()
                                            .any(|problem| problem.path == *path && problem.issue == lightcraft_engine::catalog::rules::Issue::AlbumLoop)
                                    } else { false };
                                    button(("smart-choice", index), label, p, ButtonVariant::Ghost)
                                        .justify_start()
                                        .when(unavailable, |button| button.opacity(0.45))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if unavailable { return; }
                                            this.choose_smart_value(
                                                choice.clone(),
                                                value.clone(),
                                                cx,
                                            );
                                            if let Some(dialog) = &this.smart_dialog {
                                                window.focus(&dialog.focus);
                                            }
                                        }))
                                },
                            )),
                        ),
                )
                .into_any_element(),
        )
    }
    fn choose_smart_value(&mut self, picker: Picker, value: Value, cx: &mut Context<Self>) {
        self.smart_edit(cx, move |rules| match picker {
            Picker::Date(_, _) => {}
            Picker::Mode(path) => {
                if let Some(group) = smart_rules::group_mut(rules, &path) {
                    group.mode = match value.as_str() {
                        Some("any") => Match::Any,
                        Some("none") => Match::None,
                        _ => Match::All,
                    };
                }
            }
            Picker::Field(path) => {
                if let Some(rule) = smart_rules::rule_mut(rules, &path) {
                    smart_rules::change_field(rule, value.as_str().unwrap_or("rating"));
                }
            }
            Picker::Operator(path) => {
                if let Some(rule) = smart_rules::rule_mut(rules, &path) {
                    smart_rules::change_operator(rule, value.as_str().unwrap_or("is"));
                }
            }
            Picker::Value(path) => {
                if let Some(Rule::Field { value: target, .. }) = smart_rules::rule_mut(rules, &path)
                {
                    *target = value;
                }
            }
            Picker::Unit(path) => {
                if let Some(Rule::Field { value: target, .. }) = smart_rules::rule_mut(rules, &path)
                {
                    let n = target.get("n").cloned().unwrap_or_else(|| target.clone());
                    *target = json!({"n":n,"unit":value});
                }
            }
        });
    }
}
