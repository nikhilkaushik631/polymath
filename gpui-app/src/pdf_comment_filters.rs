//! Original Reader comment sort/filter semantics; retained independently of the UI.
//! Prepared separately from the first mounted Comments checkpoint.
use pdfcraft_render::Annotation;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SortBy {
    #[default]
    Page,
    Author,
    Date,
    Type,
    Color,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Type,
    Author,
    Status,
    Color,
    Checkmark,
}
#[derive(Default)]
pub struct Filters {
    pub sort: SortBy,
    pub hidden: BTreeMap<Category, BTreeSet<String>>,
}
impl Filters {
    pub fn active(&self) -> bool {
        self.hidden.values().any(|values| !values.is_empty())
    }
    pub fn shown(&self, category: Category, value: &str) -> bool {
        self.hidden
            .get(&category)
            .is_none_or(|values| !values.contains(value))
    }
    pub fn toggle(&mut self, category: Category, value: String) {
        let values = self.hidden.entry(category).or_default();
        if !values.remove(&value) {
            values.insert(value);
        }
    }
    pub fn clear(&mut self) {
        self.hidden.clear();
    }
    pub fn options(&self, category: Category, annotations: &[Annotation]) -> Vec<String> {
        let value: fn(&Annotation) -> String = match category {
            Category::Status => {
                return ["None", "Accepted", "Rejected", "Cancelled", "Completed"]
                    .map(String::from)
                    .to_vec();
            }
            Category::Checkmark => return ["Checked", "Unchecked"].map(String::from).to_vec(),
            Category::Type => |a| kind(a).to_owned(),
            Category::Author => |a| a.author.clone().unwrap_or_default(),
            Category::Color => color_key,
        };
        annotations
            .iter()
            .filter(|a| a.in_reply_to.is_none() && a.subtype != "Popup")
            .map(value)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    pub fn roots<'a>(&self, annotations: &'a [Annotation], query: &str) -> Vec<&'a Annotation> {
        let mut threads: BTreeMap<&str, Vec<&Annotation>> = BTreeMap::new();
        for annotation in annotations {
            if let Some(parent) = annotation.in_reply_to.as_deref() {
                threads.entry(parent).or_default().push(annotation);
            }
        }
        let query = query.trim().to_lowercase();
        let matches = |a: &Annotation| {
            [a.author.as_deref(), a.contents.as_deref(), Some(kind(a))]
                .into_iter()
                .flatten()
                .any(|text| text.to_lowercase().contains(&query))
        };
        let mut roots = annotations
            .iter()
            .filter(|a| a.in_reply_to.is_none() && a.subtype != "Popup")
            .filter(|a| {
                let thread = a
                    .name
                    .as_deref()
                    .and_then(|name| threads.get(name))
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let status = thread
                    .iter()
                    .rev()
                    .filter(|a| !a.is_mark())
                    .find_map(|a| a.state.as_deref())
                    .unwrap_or("None");
                let marked = thread
                    .iter()
                    .rev()
                    .find(|a| a.is_mark())
                    .is_some_and(|a| a.state.as_deref() == Some("Marked"));
                (query.is_empty() || matches(a) || thread.iter().any(|a| matches(a)))
                    && self.shown(Category::Type, kind(a))
                    && self.shown(Category::Author, a.author.as_deref().unwrap_or_default())
                    && self.shown(Category::Status, status)
                    && self.shown(Category::Color, &color_key(a))
                    && self.shown(
                        Category::Checkmark,
                        if marked { "Checked" } else { "Unchecked" },
                    )
            })
            .collect::<Vec<_>>();
        match self.sort {
            SortBy::Page => {}
            SortBy::Author => {
                roots.sort_by_key(|a| a.author.as_deref().unwrap_or_default().to_lowercase())
            }
            SortBy::Date => roots.sort_by(|a, b| b.modified.cmp(&a.modified)),
            SortBy::Type => roots.sort_by_key(|a| kind(a).to_owned()),
            SortBy::Color => roots.sort_by_key(|a| color_key(a)),
        }
        roots
    }
}
pub fn color_key(a: &Annotation) -> String {
    a.color
        .map(|c| {
            format!(
                "{:02X}{:02X}{:02X}",
                (c[0] * 255.) as u8,
                (c[1] * 255.) as u8,
                (c[2] * 255.) as u8
            )
        })
        .unwrap_or_default()
}
pub fn kind(a: &Annotation) -> &str {
    match a.intent.as_deref() {
        Some("FreeTextCallout") => "Callout",
        Some("PolygonCloud") => "Cloud",
        Some("FreeTextTypeWriter") => "Typewriter",
        _ => match a.subtype.as_str() {
            "Text" => "Note",
            "FreeText" => "Text box",
            "StrikeOut" => "Strikethrough",
            "Square" => "Rectangle",
            "Circle" => "Oval",
            "Ink" => "Drawing",
            "PolyLine" => "Polyline",
            "FileAttachment" => "Attachment",
            "Caret" => "Insert text",
            value => value,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn annotation(
        name: &str,
        parent: Option<&str>,
        author: &str,
        text: &str,
        state: Option<&str>,
    ) -> Annotation {
        Annotation {
            page: 0,
            subtype: "Text".into(),
            author: Some(author.into()),
            contents: Some(text.into()),
            modified: None,
            name: Some(name.into()),
            in_reply_to: parent.map(String::from),
            rect: [0., 0., 20., 20.],
            color: None,
            index: 0,
            state: state.map(String::from),
            quads: Vec::new(),
            locked: false,
            intent: None,
        }
    }
    #[test]
    fn reply_search_respects_independent_root_filters_and_latest_review_state() {
        let annotations = vec![
            annotation("root", None, "Reviewer", "Review paragraph", None),
            annotation("reply", Some("root"), "Editor", "Corrected spelling", None),
            annotation("accepted", Some("root"), "Reviewer", "", Some("Accepted")),
            annotation("rejected", Some("root"), "Reviewer", "", Some("Rejected")),
            annotation("marked", Some("root"), "Reviewer", "", Some("Marked")),
        ];
        let mut filters = Filters::default();
        assert_eq!(filters.roots(&annotations, "corrected").len(), 1);
        filters.toggle(Category::Status, "Accepted".into());
        assert_eq!(filters.roots(&annotations, "corrected").len(), 1);
        filters.toggle(Category::Status, "Rejected".into());
        assert!(filters.roots(&annotations, "corrected").is_empty());
        filters.toggle(Category::Status, "Rejected".into());
        filters.toggle(Category::Checkmark, "Checked".into());
        assert!(filters.roots(&annotations, "corrected").is_empty());
        filters.clear();
        filters.toggle(Category::Author, "Editor".into());
        assert_eq!(
            filters.roots(&annotations, "corrected").len(),
            1,
            "Author filter addresses the thread root, while search includes replies"
        );
        filters.toggle(Category::Author, "Reviewer".into());
        assert!(filters.roots(&annotations, "corrected").is_empty());
    }
}
