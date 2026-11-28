//! Native state for the original Import review. Mounted with its complete UI/lifecycle.
use super::import_options::ImportReview;
use super::*;

pub(super) struct ImportDialog {
    pub review: ImportReview,
    pub fields: BTreeMap<&'static str, Entity<TextInput>>,
    pub focus: FocusHandle,
    pub needs_focus: bool,
    pub error: String,
    pub picker: Option<&'static str>,
    pub thumbnails: BTreeMap<usize, Arc<RenderImage>>,
    pub pending: BTreeSet<usize>,
    pub failed: BTreeSet<usize>,
    pub generation: u64,
}
impl ImportDialog {
    pub(super) fn new(
        review: ImportReview,
        generation: u64,
        dark: bool,
        cx: &mut Context<ImagesView>,
    ) -> Self {
        let fields = [
            ("albumName", review.new_album.as_str(), "Imported Photos"),
            ("keywords", review.keywords.as_str(), "comma, separated"),
            (
                "folderTemplate",
                review.folder_template.as_str(),
                "{date:%Y}/{date:%Y%m%d}",
            ),
            (
                "rename",
                review.rename.as_str(),
                "keep names — or e.g. {date}_{seq:3}",
            ),
        ]
        .into_iter()
        .map(|(key, value, placeholder)| {
            let input = cx.new(|cx| {
                let mut input = TextInput::new(value, dark, cx);
                input.set_placeholder(placeholder, cx);
                input
            });
            (key, input)
        })
        .collect();
        Self {
            review,
            fields,
            focus: cx.focus_handle(),
            needs_focus: true,
            error: String::new(),
            picker: None,
            thumbnails: BTreeMap::new(),
            pending: BTreeSet::new(),
            failed: BTreeSet::new(),
            generation,
        }
    }
    pub(super) fn selected(&self, cx: &App) -> Result<(ImportReview, Value), String> {
        let mut review = self.review.clone();
        let text = |key: &'static str| {
            self.fields
                .get(key)
                .map(|field| field.read(cx).text().trim().to_owned())
                .unwrap_or_default()
        };
        if review.album.is_none() && !review.new_album.is_empty() {
            review.new_album = text("albumName");
            if review.new_album.is_empty() {
                return Err("Enter a name for the new album.".into());
            }
        }
        review.keywords = text("keywords");
        review.folder_template = text("folderTemplate");
        review.rename = text("rename");
        let mut params = review.params()?;
        params["paths"] = json!(review.selected_paths());
        Ok((review, params))
    }
}
