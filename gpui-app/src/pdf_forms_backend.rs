//! Renderer-independent Prepare Form drafts, ported from reader/ui-egui/prepare.rs.
//! Differential properties preserve scripts, appearances and options the user did not edit.
use super::*;
use pdfcraft_engine::form_scripts::{Calculate, Format, Validate};
use pdfcraft_engine::{FieldLook, FieldProps, FormField, FormFieldKind, NewField};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldTool {
    Text,
    CheckBox,
    Radio,
    Combo,
    List,
    Button,
    Image,
    Date,
    Signature,
}

pub const FIELD_TOOLS: [FieldTool; 9] = [
    FieldTool::Text,
    FieldTool::CheckBox,
    FieldTool::Radio,
    FieldTool::Combo,
    FieldTool::List,
    FieldTool::Button,
    FieldTool::Image,
    FieldTool::Date,
    FieldTool::Signature,
];

impl FieldTool {
    pub fn command(self) -> &'static str {
        match self {
            FieldTool::Text => "form.add.text",
            FieldTool::CheckBox => "form.add.checkbox",
            FieldTool::Radio => "form.add.radio",
            FieldTool::Combo => "form.add.combo",
            FieldTool::List => "form.add.list",
            FieldTool::Button => "form.add.button",
            FieldTool::Image => "form.add.image",
            FieldTool::Date => "form.add.date",
            FieldTool::Signature => "form.add.signature",
        }
    }

    pub fn from_command(id: &str) -> Option<Self> {
        FIELD_TOOLS.into_iter().find(|t| t.command() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            FieldTool::Text => "Text field",
            FieldTool::CheckBox => "Checkbox",
            FieldTool::Radio => "Radio button",
            FieldTool::Combo => "Drop-down list",
            FieldTool::List => "List box",
            FieldTool::Button => "Button",
            FieldTool::Image => "Image field",
            FieldTool::Date => "Date field",
            FieldTool::Signature => "Digital signature",
        }
    }

    /// The field a click or drag creates. Radio buttons dropped next to a selected radio group
    /// join it with the next free choice.
    pub fn new_field(self, join: Option<&FormField>) -> NewField {
        match self {
            FieldTool::Text => NewField::Text { multiline: false },
            FieldTool::CheckBox => NewField::CheckBox,
            FieldTool::Radio => match join.filter(|f| f.kind == FormFieldKind::Radio) {
                Some(g) => {
                    let taken: Vec<&str> = g
                        .widgets
                        .iter()
                        .filter_map(|w| w.on_state.as_deref())
                        .collect();
                    let export = (1..=u64::MAX)
                        .map(|i| format!("Choice{i}"))
                        .find(|c| !taken.contains(&c.as_str()))
                        .unwrap_or_else(|| "Choice".into());
                    NewField::Radio {
                        group: Some(g.name.clone()),
                        export,
                    }
                }
                None => NewField::Radio {
                    group: None,
                    export: "Choice1".into(),
                },
            },
            FieldTool::Combo => NewField::Combo {
                options: Vec::new(),
                editable: false,
            },
            FieldTool::List => NewField::List {
                options: Vec::new(),
                multi: false,
            },
            FieldTool::Button => NewField::Button {
                caption: String::new(),
            },
            FieldTool::Image => NewField::Image,
            FieldTool::Date => NewField::Date,
            FieldTool::Signature => NewField::Signature,
        }
    }

    /// Width and height in points of a field placed with a single click.
    pub fn default_size(self) -> (f64, f64) {
        match self {
            FieldTool::CheckBox | FieldTool::Radio => (14.0, 14.0),
            FieldTool::List => (144.0, 54.0),
            FieldTool::Button => (72.0, 22.0),
            FieldTool::Image => (144.0, 108.0),
            FieldTool::Signature => (180.0, 36.0),
            FieldTool::Date => (108.0, 22.0),
            FieldTool::Text | FieldTool::Combo => (144.0, 22.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldTab {
    General,
    Appearance,
    Position,
    Options,
    Format,
    Validate,
    Calculate,
    Actions,
}

/// Actions tab: the "Select Action" choices.
pub const ACTION_KINDS: [&str; 8] = [
    "Run a JavaScript",
    "Open a web link",
    "Reset a form",
    "Execute a menu item",
    "Go to a page view",
    "Show a field",
    "Hide a field",
    "Submit a form",
];

/// Actions tab: the action being added.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionDraft {
    pub trigger: pdfcraft_engine::FieldTrigger,
    pub kind: usize,
    /// The script, URL, field names (comma-separated), menu item or page number.
    pub text: String,
}

impl Default for ActionDraft {
    fn default() -> Self {
        ActionDraft {
            trigger: pdfcraft_engine::FieldTrigger::MouseUp,
            kind: 0,
            text: String::new(),
        }
    }
}

impl ActionDraft {
    pub fn action(&self) -> Result<pdfcraft_engine::FieldAction, String> {
        use pdfcraft_engine::FieldAction as A;
        let t = self.text.trim();
        let names = || {
            t.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        Ok(match self.kind {
            0 => A::JavaScript(self.text.clone()),
            1 if !t.is_empty() => A::Uri(t.to_string()),
            2 => A::Reset(names()),
            3 => A::Named(if t.is_empty() {
                "Print".into()
            } else {
                t.to_string()
            }),
            4 => A::GoTo(
                t.parse::<usize>()
                    .ok()
                    .filter(|p| *p >= 1)
                    .ok_or("Enter a page number")?
                    - 1,
            ),
            5 if !t.is_empty() => A::ShowHide {
                fields: names(),
                hide: false,
            },
            6 if !t.is_empty() => A::ShowHide {
                fields: names(),
                hide: true,
            },
            7 if !t.is_empty() => A::Submit(t.to_string()),
            1 | 7 => return Err("Enter a URL".into()),
            _ => return Err("Enter the field names".into()),
        })
    }
}

/// The Field Properties dialog's working copy.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDraft {
    pub field: String,
    pub kind: FormFieldKind,
    pub widget: usize,
    pub tab: FieldTab,
    pub name: String,
    pub tooltip: String,
    pub read_only: bool,
    pub required: bool,
    pub multiline: bool,
    pub limit: bool,
    pub max_len: usize,
    pub options: Vec<String>,
    pub new_option: String,
    /// `/Ff` as edited on the Options tab.
    pub flags: u32,
    /// Field Properties ▸ General ▸ Locked.
    pub locked: bool,
    /// `/Q`: 0 left, 1 centre, 2 right.
    pub quadding: i64,
    /// `/DV` (text and choices), or the default state (buttons: empty = off).
    pub default: String,
    /// Check boxes and radio buttons: this widget's "on" state (export value).
    pub on_state: String,
    /// 0 = auto.
    pub font_size: f64,
    /// Left, bottom, width, height in points.
    pub position: [f64; 4],
    /// `/MK /R`: 0, 90, 180 or 270 degrees counterclockwise.
    pub rotation: i64,
    pub look: Option<FieldLook>,
    /// Check boxes and radio buttons: the mark when on (Options tab).
    pub check_style: Option<pdfcraft_engine::CheckStyle>,
    pub format: Format,
    pub validate: Validate,
    pub calculate: Calculate,
    /// Every other field's name (the Calculate tab picks from them).
    pub others: Vec<String>,
    /// Actions tab: each trigger's action, and the one being added.
    pub actions: Vec<(pdfcraft_engine::FieldTrigger, pdfcraft_engine::FieldAction)>,
    pub new_action: ActionDraft,
    original: Box<Option<FieldDraft>>,
}

pub(crate) fn da_size(da: &str) -> f64 {
    let mut previous = "";
    let mut size = 0.0;
    for token in da.split_whitespace() {
        if token == "Tf" {
            size = previous
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v >= 0.0)
                .unwrap_or(0.0);
        }
        previous = token;
    }
    size
}

pub(crate) fn da_font(da: &str) -> &str {
    let (mut two_back, mut previous, mut font) = ("", "", "Helv");
    for token in da.split_whitespace() {
        if token == "Tf" {
            font = two_back.trim_start_matches('/');
        }
        two_back = previous;
        previous = token;
    }
    font
}

impl FieldDraft {
    pub fn new(f: &FormField, widget: usize) -> Self {
        let r = f.widgets.get(widget).map(|w| w.rect).unwrap_or_default();
        let mut d = FieldDraft {
            field: f.name.clone(),
            kind: f.kind,
            widget,
            tab: FieldTab::General,
            name: f.name.rsplit('.').next().unwrap_or(&f.name).to_string(),
            tooltip: f.tooltip.clone().unwrap_or_default(),
            read_only: f.read_only(),
            required: f.has(pdfcraft_engine::field_flags::REQUIRED),
            multiline: f.has(pdfcraft_engine::field_flags::MULTILINE),
            limit: f.max_len.is_some(),
            max_len: f.max_len.unwrap_or(0),
            options: f.options.iter().map(|(_, d)| d.clone()).collect(),
            new_option: String::new(),
            flags: f.flags,
            locked: f.locked(),
            quadding: f.quadding,
            default: f.default.first().cloned().unwrap_or_default(),
            on_state: f
                .widgets
                .get(widget)
                .and_then(|w| w.on_state.clone())
                .unwrap_or_default(),
            font_size: da_size(&f.da),
            position: [r[0], r[1], r[2] - r[0], r[3] - r[1]],
            rotation: f.widgets.get(widget).map(|w| w.rotation).unwrap_or(0),
            look: None,
            check_style: None,
            format: f.actions.format.clone(),
            validate: f.actions.validate.clone(),
            calculate: f.actions.calculate.clone(),
            others: Vec::new(),
            actions: Vec::new(),
            new_action: ActionDraft::default(),
            original: Box::new(None),
        };
        d.original = Box::new(Some(d.clone()));
        d
    }

    pub fn title(&self) -> &'static str {
        match self.kind {
            FormFieldKind::Text => "Text Field Properties",
            FormFieldKind::CheckBox => "Check Box Properties",
            FormFieldKind::Radio => "Radio Button Properties",
            FormFieldKind::Combo => "Dropdown Properties",
            FormFieldKind::List => "List Box Properties",
            FormFieldKind::PushButton => "Button Properties",
            FormFieldKind::Signature => "Digital Signature Properties",
        }
    }

    pub fn tabs(&self) -> Vec<(FieldTab, &'static str)> {
        let mut t = vec![
            (FieldTab::General, "General"),
            (FieldTab::Appearance, "Appearance"),
            (FieldTab::Position, "Position"),
        ];
        if !matches!(
            self.kind,
            FormFieldKind::PushButton | FormFieldKind::Signature
        ) {
            t.push((FieldTab::Options, "Options"));
        }
        if matches!(self.kind, FormFieldKind::Text | FormFieldKind::Combo) {
            t.extend([
                (FieldTab::Format, "Format"),
                (FieldTab::Validate, "Validate"),
                (FieldTab::Calculate, "Calculate"),
            ]);
        }
        t.push((FieldTab::Actions, "Actions"));
        t
    }

    /// The properties that changed (`None` when nothing did).
    pub fn props(&self) -> Option<FieldProps> {
        let o = self.original.as_ref().as_ref()?;
        let ch = |a: bool, b: bool| (a != b).then_some(a);
        let p = FieldProps {
            name: (self.name.trim() != o.name).then(|| self.name.trim().to_string()),
            tooltip: (self.tooltip != o.tooltip).then(|| self.tooltip.clone()),
            read_only: ch(self.read_only, o.read_only),
            required: ch(self.required, o.required),
            multiline: ch(self.multiline, o.multiline),
            max_len: ((self.limit, self.max_len) != (o.limit, o.max_len))
                .then_some((self.limit && self.max_len > 0).then_some(self.max_len)),
            options: (self.options != o.options).then(|| self.options.clone()),
            font_size: ((self.font_size - o.font_size).abs() > 1e-6).then_some(self.font_size),
            rect: (self.position != o.position).then(|| {
                let [x, y, w, h] = self.position;
                (self.widget, [x, y, x + w.max(4.0), y + h.max(4.0)])
            }),
            rotation: (self.rotation != o.rotation).then_some((self.widget, self.rotation)),
            look: (self.look != o.look).then_some(self.look).flatten(),
            appearance: None,
            check_style: (self.check_style != o.check_style)
                .then_some(self.check_style)
                .flatten(),
            format: (self.format != o.format).then(|| self.format.clone()),
            validate: (self.validate != o.validate).then(|| self.validate.clone()),
            calculate: (self.calculate != o.calculate).then(|| self.calculate.clone()),
            flags: OPTION_FLAGS
                .iter()
                .filter(|b| (self.flags ^ o.flags) & **b != 0)
                .map(|b| (*b, self.flags & b != 0))
                .collect(),
            quadding: (self.quadding != o.quadding).then_some(self.quadding),
            locked: ch(self.locked, o.locked),
            actions: (self.actions != o.actions).then(|| self.actions.clone()),
            default_value: (self.default != o.default)
                .then(|| (!self.default.is_empty()).then(|| self.default.clone())),
        };
        (p != FieldProps::default()).then_some(p)
    }
}

/// The `/Ff` bits the Options tab edits.
const OPTION_FLAGS: [u32; 10] = {
    use pdfcraft_engine::field_flags as ff;
    [
        ff::DO_NOT_SCROLL,
        ff::RICH_TEXT,
        ff::PASSWORD,
        ff::FILE_SELECT,
        ff::DO_NOT_SPELL_CHECK,
        ff::COMB,
        ff::SORT,
        ff::EDIT,
        ff::MULTI_SELECT,
        ff::COMMIT_ON_SEL_CHANGE,
    ]
};

impl PdfDocument {
    pub fn detect_form_fields(&mut self) -> Result<usize, String> {
        let names = self
            .session
            .auto_detect_fields(self.id, &[])
            .map_err(|error| error.to_string())?;
        self.refresh_info()?;
        Ok(names.len())
    }
    pub fn field_draft(&self, name: &str, widget: usize) -> Result<FieldDraft, String> {
        let doc = self
            .session
            .get(self.id)
            .ok_or("The PDF session has closed")?;
        let field = doc
            .form
            .iter()
            .find(|field| field.name == name)
            .ok_or("This field no longer exists")?;
        if widget >= field.widgets.len() {
            return Err("This field widget no longer exists".into());
        }
        let mut draft = FieldDraft::new(field, widget);
        draft.look = doc.field_look(name);
        draft.check_style = doc.field_check_style(name);
        draft.actions = doc.field_actions(name);
        draft.others = doc
            .form
            .iter()
            .filter(|field| field.name != name)
            .map(|field| field.name.clone())
            .collect();
        let mut original = draft.clone();
        original.original = Box::new(None);
        draft.original = Box::new(Some(original));
        Ok(draft)
    }
}

impl FieldDraft {
    pub fn initially_locked(&self) -> bool {
        self.original
            .as_ref()
            .as_ref()
            .is_some_and(|draft| draft.locked)
    }
    pub fn validated_props(&self) -> Result<Option<FieldProps>, String> {
        if self.name.trim().is_empty() {
            return Err("Enter a field name".into());
        }
        if !self.font_size.is_finite() || !(0.0..=1000.0).contains(&self.font_size) {
            return Err("Choose a font size between 0 (Auto) and 1000 points".into());
        }
        if !self
            .position
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 14400.0)
            || self.position[2] < 4.0
            || self.position[3] < 4.0
        {
            return Err(
                "Field dimensions must be at least 4 points and within 14400 points".into(),
            );
        }
        if self.limit && self.max_len == 0 {
            return Err("The character limit must be at least 1".into());
        }
        Ok(self.props())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn document() -> PdfDocument {
        let bytes = Session::new()
            .convert_to_pdf("blank.txt", &Arc::new(b"Form fixture".to_vec()))
            .unwrap()
            .1;
        PdfDocument::from_bytes("form.pdf", (*bytes).clone(), None).unwrap()
    }
    #[test]
    fn form_properties_keep_unedited_values_and_support_undo() {
        let mut doc = document();
        doc.apply(Edit::AddField {
            page: 0,
            rect: [40., 500., 190., 524.],
            kind: NewField::Text { multiline: false },
            name: Some("Original".into()),
        })
        .unwrap();
        let mut draft = doc.field_draft("Original", 0).unwrap();
        assert_eq!(draft.validated_props().unwrap(), None);
        draft.name = "Renamed".into();
        draft.required = true;
        draft.tooltip = "Your name".into();
        let props = draft.validated_props().unwrap().unwrap();
        assert!(props.look.is_none() && props.format.is_none() && props.actions.is_none());
        doc.apply(Edit::SetFieldProps {
            name: "Original".into(),
            props: Box::new(props),
        })
        .unwrap();
        assert_eq!(doc.form_fields()[0].name, "Renamed");
        assert!(doc.form_fields()[0].has(pdfcraft_engine::field_flags::REQUIRED));
        doc.undo().unwrap();
        assert_eq!(doc.form_fields()[0].name, "Original");
    }
    #[test]
    fn form_component_defaults_and_invalid_dimensions_are_checked() {
        let mut doc = document();
        for (index, tool) in FIELD_TOOLS.into_iter().enumerate() {
            let (w, h) = tool.default_size();
            doc.apply(Edit::AddField {
                page: 0,
                rect: [
                    40.,
                    30. + index as f64 * 70.,
                    40. + w,
                    30. + index as f64 * 70. + h,
                ],
                kind: tool.new_field(None),
                name: None,
            })
            .unwrap();
        }
        assert_eq!(doc.form_fields().len(), 9);
        let name = doc.form_fields()[0].name.clone();
        let mut draft = doc.field_draft(&name, 0).unwrap();
        draft.position[2] = f64::NAN;
        assert!(draft.validated_props().is_err());
    }
}
