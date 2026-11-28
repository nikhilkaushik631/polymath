//! Retained controls for the original Smart Album rule editor.
use super::*;
use lightcraft_engine::catalog::rules::{Kind, Problem, field_kind};
use lightcraft_engine::catalog::{AlbumId, Filter, Rule, RuleSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Picker {
    Mode(Vec<usize>),
    Field(Vec<usize>),
    Operator(Vec<usize>),
    Value(Vec<usize>),
    Unit(Vec<usize>),
    Date(Vec<usize>, usize),
}
pub(super) struct SmartDialog {
    pub id: Option<u64>,
    pub parent: Option<u64>,
    pub name: Entity<TextInput>,
    pub rules: RuleSet,
    pub inputs: BTreeMap<Vec<usize>, Vec<Entity<TextInput>>>,
    pub subscriptions: Vec<Subscription>,
    pub picker: Option<Picker>,
    pub date_view: Option<super::smart_date::View>,
    pub focus: FocusHandle,
    pub needs_focus: bool,
    pub submit_requested: bool,
    pub name_subscription: Option<Subscription>,
    pub error: String,
    pub cache: Option<(u64, String, RuleSet, Vec<Problem>, usize)>,
}
impl SmartDialog {
    pub fn read_rules(&self, cx: &App) -> RuleSet {
        let mut rules = self.rules.clone();
        for (path, inputs) in &self.inputs {
            if let Some(rule) = smart_rules::rule_mut(&mut rules, path) {
                let values = inputs
                    .iter()
                    .map(|input| input.read(cx).text().to_owned())
                    .collect::<Vec<_>>();
                if smart_rules::text_values(rule) != values {
                    smart_rules::set_text_values(rule, &values);
                }
            }
        }
        rules
    }
    pub fn commit_inputs(&mut self, cx: &App) {
        self.rules = self.read_rules(cx);
        self.inputs.clear();
        self.subscriptions.clear();
        self.cache = None;
    }
    pub fn ensure_inputs(&mut self, dark: bool, cx: &mut Context<ImagesView>) {
        fn collect(rules: &RuleSet, path: &[usize], rows: &mut Vec<(Vec<usize>, Vec<String>)>) {
            for (index, rule) in rules.rules.iter().enumerate() {
                let mut path = path.to_vec();
                path.push(index);
                match rule {
                    Rule::Group { group } => collect(group, &path, rows),
                    Rule::Field { field, op, .. }
                        if !matches!(
                            field_kind(field),
                            Some(Kind::Choice(_) | Kind::Bool | Kind::Album)
                        ) && !matches!(op.as_str(), "isEmpty" | "isNotEmpty") =>
                    {
                        rows.push((path, smart_rules::text_values(rule)))
                    }
                    _ => {}
                }
            }
        }
        let mut rows = vec![];
        collect(&self.rules, &[], &mut rows);
        for (path, values) in rows {
            if self.inputs.contains_key(&path) {
                continue;
            }
            let inputs = values
                .into_iter()
                .map(|text| {
                    let input = cx.new(|cx| TextInput::new(&text, dark, cx));
                    self.subscriptions.push(
                        cx.subscribe(&input, |_, _, _: &crate::editors::input::Changed, cx| {
                            cx.notify()
                        }),
                    );
                    self.subscriptions.push(cx.subscribe(
                        &input,
                        |this, _, _: &crate::editors::input::Submitted, cx| {
                            if let Some(dialog) = &mut this.smart_dialog {
                                dialog.submit_requested = true;
                            }
                            cx.notify();
                        },
                    ));
                    input
                })
                .collect();
            self.inputs.insert(path, inputs);
        }
    }
    pub fn evaluate(
        &mut self,
        catalog: &lightcraft_engine::catalog::Catalog,
        today: String,
        cx: &App,
    ) -> (Vec<Problem>, usize) {
        let rules = self.read_rules(cx);
        let clock = if rules.depends_on_now() {
            today
        } else {
            String::new()
        };
        if let Some((revision, date, cached, problems, count)) = &self.cache {
            if *revision == catalog.revision && date == &clock && cached == &rules {
                return (problems.clone(), *count);
            }
        }
        let problems = rules.check_for(catalog, self.id.map(AlbumId));
        let mut filter = Filter::default();
        filter.library_folder = self
            .id
            .and_then(|id| catalog.album(AlbumId(id)))
            .and_then(|album| album.smart.as_ref())
            .and_then(|filter| filter.library_folder.clone());
        filter.rule_set = Some(rules.clone());
        let count = if problems.is_empty() {
            catalog.query(&filter, &Default::default()).len()
        } else {
            0
        };
        self.cache = Some((catalog.revision, clock, rules, problems.clone(), count));
        (problems, count)
    }
}
