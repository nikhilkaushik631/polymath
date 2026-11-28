//! State for the original Images Export dialog; renderer controls use engine options directly.
use super::*;
use lightcraft_engine::export::{ExportFormat, ExportOptions, Resize};

pub(super) struct ExportDialog {
    pub options: ExportOptions,
    pub resize: Resize,
    pub full_size: bool,
    pub graphic: bool,
    pub fields: BTreeMap<&'static str, Entity<TextInput>>,
    pub error: String,
    pub focus: FocusHandle,
    pub needs_focus: bool,
    pub subscriptions: Vec<Subscription>,
}
impl ExportDialog {
    pub(super) fn new(dark: bool, cx: &mut Context<ImagesView>) -> Self {
        let options = ExportOptions::default();
        let resize = Resize::default();
        let fields = [
            ("quality", options.quality.to_string()),
            ("size", resize.value.to_string()),
            ("height", resize.height.to_string()),
            ("ppi", options.ppi.to_string()),
            ("limitKb", "0".into()),
            ("naming", options.naming.clone()),
            ("start", options.start_number.to_string()),
            ("folder", String::new()),
            ("subfolder", options.subfolder.clone()),
            ("watermark", "© ".into()),
            ("graphic", String::new()),
            ("watermarkSize", "3.5".into()),
            ("watermarkWidth", "20".into()),
            ("watermarkOpacity", "70".into()),
            ("watermarkInsetX", "2.5".into()),
            ("watermarkInsetY", "2.5".into()),
            ("photosAlbum", String::new()),
            ("presetName", String::new()),
        ]
        .into_iter()
        .map(|(name, value)| {
            let input = cx.new(|cx| TextInput::new(&value, dark, cx));
            (name, input)
        })
        .collect();
        Self {
            options,
            resize,
            full_size: true,
            graphic: false,
            fields,
            error: String::new(),
            focus: cx.focus_handle(),
            needs_focus: true,
            subscriptions: Vec::new(),
        }
    }
    pub(super) fn text(&self, name: &'static str, cx: &App) -> String {
        self.fields
            .get(name)
            .map(|field| field.read(cx).text().trim().to_owned())
            .unwrap_or_default()
    }
    pub(super) fn number(
        &self,
        name: &'static str,
        label: &str,
        min: f64,
        max: f64,
        cx: &App,
    ) -> Result<f64, String> {
        self.text(name, cx)
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite() && *value >= min && *value <= max)
            .ok_or_else(|| format!("Enter {label} between {min} and {max}."))
    }
    pub(super) fn selected_options(&self, cx: &App) -> Result<ExportOptions, String> {
        let mut options = self.options.clone();
        options.naming = self.text("naming", cx);
        if options.naming.is_empty() {
            return Err("Enter a file name pattern.".into());
        }
        options.subfolder = self.text("subfolder", cx);
        options.start_number =
            self.number("start", "a starting number", 1.0, u32::MAX as f64, cx)? as u32;
        options.photos_album = self.text("photosAlbum", cx);
        if matches!(options.format, ExportFormat::Jpeg | ExportFormat::Avif)
            || (options.format == ExportFormat::Jxl && !options.jxl_lossless)
        {
            options.quality = self.number("quality", "quality", 1.0, 100.0, cx)? as u8;
        }
        if options.format == ExportFormat::Jpeg {
            let limit = self.number(
                "limitKb",
                "a file size limit in KB (0 for no limit)",
                0.0,
                u32::MAX as f64,
                cx,
            )? as u32;
            options.limit_kb = (limit > 0).then_some(limit);
        }
        if options.format.is_rendered() {
            options.ppi = self.number("ppi", "resolution", 1.0, u16::MAX as f64, cx)? as u16;
            options.resize = if self.full_size {
                None
            } else {
                let mut resize = self.resize;
                resize.value = self.number("size", "an output size", 0.01, 1_000_000.0, cx)? as f32;
                if resize.mode == lightcraft_engine::export::ResizeMode::Dimensions {
                    resize.height = self.number("height", "height", 1.0, 65535.0, cx)? as u32;
                }
                Some(resize)
            };
            if let Some(watermark) = &mut options.watermark {
                watermark.text = self.text("watermark", cx);
                watermark.image = if self.graphic {
                    self.text("graphic", cx)
                } else {
                    String::new()
                };
                watermark.size =
                    (self.number("watermarkSize", "watermark text size", 0.1, 100.0, cx)? / 100.0)
                        as f32;
                watermark.image_width =
                    (self.number("watermarkWidth", "graphic width", 0.1, 100.0, cx)? / 100.0)
                        as f32;
                watermark.opacity =
                    (self.number("watermarkOpacity", "watermark opacity", 0.0, 100.0, cx)? / 100.0)
                        as f32;
                watermark.inset_x =
                    (self.number("watermarkInsetX", "horizontal inset", 0.0, 100.0, cx)? / 100.0)
                        as f32;
                watermark.inset_y =
                    (self.number("watermarkInsetY", "vertical inset", 0.0, 100.0, cx)? / 100.0)
                        as f32;
            }
        }
        // Preserve the engine's option validation and format-dependent semantics.
        ExportOptions::from_params(&options.to_json()).map_err(|error| error.to_string())
    }
    pub(super) fn set_options(&mut self, options: ExportOptions, cx: &mut Context<ImagesView>) {
        self.full_size = options.resize.is_none();
        self.resize = options.resize.unwrap_or_default();
        self.graphic = options
            .watermark
            .as_ref()
            .is_some_and(|watermark| !watermark.image.is_empty());
        let watermark = options.watermark.clone().unwrap_or_default();
        for (key, value) in [
            ("quality", options.quality.to_string()),
            ("size", self.resize.value.to_string()),
            ("height", self.resize.height.to_string()),
            ("ppi", options.ppi.to_string()),
            ("limitKb", options.limit_kb.unwrap_or(0).to_string()),
            ("naming", options.naming.clone()),
            ("start", options.start_number.to_string()),
            ("subfolder", options.subfolder.clone()),
            (
                "watermark",
                options
                    .watermark
                    .as_ref()
                    .map(|value| value.text.clone())
                    .unwrap_or_default(),
            ),
            (
                "graphic",
                options
                    .watermark
                    .as_ref()
                    .map(|value| value.image.clone())
                    .unwrap_or_default(),
            ),
            ("photosAlbum", options.photos_album.clone()),
            ("watermarkSize", (watermark.size * 100.0).to_string()),
            (
                "watermarkWidth",
                (watermark.image_width * 100.0).to_string(),
            ),
            ("watermarkOpacity", (watermark.opacity * 100.0).to_string()),
            ("watermarkInsetX", (watermark.inset_x * 100.0).to_string()),
            ("watermarkInsetY", (watermark.inset_y * 100.0).to_string()),
        ] {
            if let Some(input) = self.fields.get(key) {
                input.update(cx, |input, cx| input.set_text(&value, cx));
            }
        }
        self.options = options;
        self.error.clear();
    }
}
