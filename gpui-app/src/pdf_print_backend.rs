//! Toolkit-free print settings ported from Reader's original print dialog.
use super::{MAX_PDF_BYTES, PdfDocument};
pub use pdfcraft_engine::print::{
    self, Binding, BookletSubset, Content, Layout, Orientation, PAPERS, PageOrder, SizeMode,
    Subset, spool,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    All,
    Current,
    Range,
    /// The pages picked in the Pages panel or the organize grid when the dialog opened.
    Selected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handling {
    Size,
    Poster,
    Multiple,
    Booklet,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PrintDraft {
    pub printers: Vec<spool::Printer>,
    /// `None` = Save as PDF.
    pub printer: Option<String>,
    pub copies: u32,
    pub collate: bool,
    pub grayscale: bool,
    pub duplex: spool::Duplex,
    pub which: Which,
    pub range: String,
    /// The pages `Which::Selected` prints (0-based, in page order); empty when none were picked.
    pub selected: Vec<usize>,
    pub subset: Subset,
    pub reverse: bool,
    pub handling: Handling,
    pub size: SizeMode,
    pub custom_scale: f64,
    pub per_sheet: usize,
    pub order: PageOrder,
    pub border: bool,
    pub auto_rotate: bool,
    pub booklet_subset: BookletSubset,
    pub binding: Binding,
    pub poster_scale: f64,
    pub overlap: f64,
    pub cut_marks: bool,
    pub orientation: Orientation,
    pub content: Content,
    pub paper: usize,
    /// The sheet shown in the preview (0-based).
    pub sheet: usize,
    pub current_page: usize,
    /// The printer driver's own options and the printer they were read for (Properties…, CUPS).
    pub driver_options: Option<(String, Vec<spool::PrinterOption>)>,
    /// Driver options set away from the printer's defaults, for `driver_options`' printer.
    pub driver_choices: std::collections::BTreeMap<String, String>,
    pub show_driver_options: bool,
    /// Why the printer's preferences window didn't open (Windows).
    pub driver_error: Option<String>,
}

impl Default for PrintDraft {
    fn default() -> Self {
        PrintDraft {
            printers: Vec::new(),
            printer: None,
            copies: 1,
            collate: true,
            grayscale: false,
            duplex: spool::Duplex::Off,
            which: Which::All,
            range: String::new(),
            selected: Vec::new(),
            subset: Subset::All,
            reverse: false,
            handling: Handling::Size,
            size: SizeMode::Fit,
            custom_scale: 100.0,
            per_sheet: 2,
            order: PageOrder::Horizontal,
            border: false,
            auto_rotate: true,
            booklet_subset: BookletSubset::BothSides,
            binding: Binding::Left,
            poster_scale: 200.0,
            overlap: 18.0,
            cut_marks: true,
            orientation: Orientation::Auto,
            content: Content::DocumentAndMarkups,
            paper: 0,
            sheet: 0,
            current_page: 0,
            driver_options: None,
            driver_choices: Default::default(),
            show_driver_options: false,
            driver_error: None,
        }
    }
}

impl PrintDraft {
    /// The engine settings for this draft (page count and labels from the document).
    pub fn settings(&self, count: usize, labels: &[String]) -> Result<print::Settings, String> {
        if self.handling == Handling::Multiple
            && self.order == PageOrder::CutStack
            && self.duplex != spool::Duplex::Off
        {
            return Err("Cut and stack needs Two-sided: Off. Print single-sided sheets.".into());
        }
        let range = match self.which {
            Which::All | Which::Selected => None,
            Which::Current => Some(self.current_page.saturating_add(1).to_string()),
            Which::Range => Some(self.range.clone()),
        };
        let pages = if self.which == Which::Selected {
            // Positions, not a typed range: a range would read numbers as page labels first.
            print::select_listed(count, &self.selected, self.subset, self.reverse)
        } else {
            print::select_pages(count, range.as_deref(), labels, self.subset, self.reverse)
        }
        .map_err(|e| e.to_string())?;
        let layout = match self.handling {
            Handling::Size => Layout::Size(match self.size {
                SizeMode::Custom(_) => SizeMode::Custom(self.custom_scale),
                m => m,
            }),
            Handling::Multiple => match Layout::multiple(self.per_sheet) {
                Layout::Multiple { cols, rows, .. } => Layout::Multiple {
                    cols,
                    rows,
                    order: self.order,
                    border: self.border,
                    auto_rotate: self.auto_rotate,
                },
                other => other,
            },
            Handling::Booklet => Layout::Booklet {
                subset: self.booklet_subset,
                binding: self.binding,
            },
            Handling::Poster => Layout::Poster {
                scale: self.poster_scale,
                overlap: self.overlap,
                cut_marks: self.cut_marks,
            },
        };
        Ok(print::Settings {
            pages,
            paper: PAPERS[self.paper.min(PAPERS.len() - 1)].1,
            orientation: self.orientation,
            layout,
            content: self.content,
        })
    }

    pub fn job(&self, title: &str) -> spool::Job {
        spool::Job {
            printer: self.printer.clone(),
            copies: self.copies.max(1),
            collate: self.collate,
            duplex: self.duplex,
            grayscale: self.grayscale,
            title: title.to_string(),
            // Only for the printer the options were read from.
            options: match (&self.printer, &self.driver_options) {
                (Some(p), Some((read_for, _))) if p == read_for => self
                    .driver_choices
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
                _ => Vec::new(),
            },
        }
    }
}

impl PrintDraft {
    pub fn validate(
        &self,
        sizes: &[(f64, f64)],
        labels: &[String],
    ) -> Result<(print::Settings, Vec<print::Sheet>), String> {
        if !(1..=999).contains(&self.copies) {
            return Err("Copies must be between 1 and 999".into());
        }
        if self.handling == Handling::Size
            && matches!(self.size, SizeMode::Custom(_))
            && (!self.custom_scale.is_finite() || !(1.0..=1000.0).contains(&self.custom_scale))
        {
            return Err("Custom scale must be between 1 and 1000 percent".into());
        }
        if self.handling == Handling::Poster
            && (!self.poster_scale.is_finite()
                || !(10.0..=1000.0).contains(&self.poster_scale)
                || !self.overlap.is_finite()
                || !(0.0..=144.0).contains(&self.overlap))
        {
            return Err("Tile scale must be 10–1000 percent and overlap 0–144 points".into());
        }
        let settings = self.settings(sizes.len(), labels)?;
        if settings.pages.len() > 10_000 {
            return Err("Print jobs are limited to 10,000 source pages".into());
        }
        if let Layout::Poster { scale, overlap, .. } = settings.layout {
            let mut total = 0.0;
            for &page in &settings.pages {
                let (width, height) = sizes[page];
                let landscape = match settings.orientation {
                    Orientation::Auto => width > height,
                    Orientation::Portrait => false,
                    Orientation::Landscape => true,
                };
                let (pw, ph) = if landscape {
                    (settings.paper.1, settings.paper.0)
                } else {
                    settings.paper
                };
                let nx = ((width * scale / 100.0 - overlap) / (pw - 2.0 * print::MARGIN - overlap))
                    .ceil()
                    .max(1.0);
                let ny = ((height * scale / 100.0 - overlap)
                    / (ph - 2.0 * print::MARGIN - overlap))
                    .ceil()
                    .max(1.0);
                let count = nx * ny;
                if !count.is_finite() || count > 1024.0 {
                    return Err("The poster would need more than 1024 sheets per page".into());
                }
                total += count;
                if total > 10_000.0 {
                    return Err("Print jobs are limited to 10,000 sheets".into());
                }
            }
        }
        let sheets = print::layout(sizes, &settings).map_err(|e| e.to_string())?;
        if sheets.len() > 10_000 {
            return Err("Print jobs are limited to 10,000 sheets".into());
        }
        Ok((settings, sheets))
    }
}

impl PdfDocument {
    pub fn save_print_copy(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
        if !bytes.starts_with(b"%PDF") || bytes.len() as u64 > MAX_PDF_BYTES {
            return Err("The print output is not a PDF within the 128 MB limit".into());
        }
        super::write_new_file(path, bytes)
    }
    pub fn print_with_settings(&self, settings: &print::Settings) -> Result<Vec<u8>, String> {
        let bytes = self
            .session
            .print_pdf(self.id, settings)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_PDF_BYTES {
            return Err("The print output exceeds 128 MB".into());
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn print_ranges_layouts_and_driver_choices_follow_original_rules() {
        let sizes = vec![(300.0, 500.0); 5];
        let labels = vec!["i".into(), "ii".into(), "1".into(), "2".into(), "3".into()];
        let mut draft = PrintDraft {
            which: Which::Range,
            range: "ii,3".into(),
            reverse: true,
            ..Default::default()
        };
        assert_eq!(draft.validate(&sizes, &labels).unwrap().0.pages, vec![4, 1]);
        draft.which = Which::Selected;
        draft.selected = vec![0, 2, 4];
        draft.reverse = false;
        draft.handling = Handling::Multiple;
        draft.per_sheet = 2;
        assert_eq!(draft.validate(&sizes, &labels).unwrap().1.len(), 2);
        draft.order = PageOrder::CutStack;
        draft.duplex = spool::Duplex::LongEdge;
        assert!(draft.validate(&sizes, &labels).is_err());
        draft.printer = Some("A".into());
        draft.driver_options = Some(("B".into(), vec![]));
        draft
            .driver_choices
            .insert("InputSlot".into(), "Tray2".into());
        assert!(draft.job("job").options.is_empty());
        draft.driver_options = Some(("A".into(), vec![]));
        assert_eq!(draft.job("job").options.len(), 1);
    }
    #[test]
    fn print_imposition_preserves_source_and_undo_state() {
        let bytes = pdfcraft_engine::Session::new()
            .create_blank(300.0, 500.0, 4)
            .unwrap();
        let document = PdfDocument::from_bytes("print.pdf", bytes.as_ref().clone(), None).unwrap();
        let before = (document.generation(), document.dirty(), document.can_undo());
        let draft = PrintDraft {
            handling: Handling::Multiple,
            per_sheet: 2,
            ..Default::default()
        };
        let (settings, sheets) = draft.validate(&vec![(300.0, 500.0); 4], &[]).unwrap();
        let output = document.print_with_settings(&settings).unwrap();
        let reopened = PdfDocument::from_bytes("printed.pdf", output, None).unwrap();
        assert_eq!(sheets.len(), 2);
        assert_eq!(reopened.info().pages.len(), 2);
        assert_eq!(
            before,
            (document.generation(), document.dirty(), document.can_undo())
        );
        // Original Auto orientation puts two portrait pages side by side on
        // landscape Letter paper; explicit Portrait would retain 612 × 792.
        assert_eq!(
            (
                reopened.info().pages[0].width,
                reopened.info().pages[0].height
            ),
            (792.0, 612.0)
        );
    }
}
