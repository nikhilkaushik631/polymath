//! Page operations shared by native PDF dialogs; all callers run these on workers.
use super::*;

#[derive(Clone)]
pub struct PdfSource {
    pub name: String,
    pub bytes: Arc<Vec<u8>>,
    pub pages: usize,
}
#[derive(Clone)]
pub enum SplitPlan {
    Pages(usize),
    Before(Vec<usize>),
    Size(usize),
    Bookmarks,
}

/// UI page ranges are one based; the engine uses zero based indices.
pub fn parse_pages(text: &str, count: usize) -> Result<Vec<usize>, String> {
    if text.trim().eq_ignore_ascii_case("all") {
        return Ok((0..count).collect());
    }
    let mut pages = std::collections::BTreeSet::new();
    for piece in text.split(',') {
        let numbers: Vec<_> = piece.trim().split('-').map(str::trim).collect();
        if numbers.len() > 2 || numbers.is_empty() {
            return Err("Use pages such as 1, 3–5 (enter 3-5), or all".into());
        }
        let start = numbers[0]
            .parse::<usize>()
            .map_err(|_| "Enter a page number or range, such as 1,3-5".to_string())?;
        let end = if numbers.len() == 2 {
            numbers[1]
                .parse::<usize>()
                .map_err(|_| "Enter a valid last page".to_string())?
        } else {
            start
        };
        if start == 0 || start > end || end > count {
            return Err(format!("Choose pages between 1 and {count}"));
        }
        pages.extend(start - 1..end);
    }
    if pages.is_empty() {
        return Err("Choose at least one page".into());
    }
    Ok(pages.into_iter().collect())
}

impl PdfDocument {
    pub fn from_created(name: &str, bytes: Arc<Vec<u8>>) -> Result<Self, String> {
        if bytes.len() as u64 > MAX_PDF_BYTES {
            return Err("The generated PDF exceeds the 128 MB document limit".into());
        }
        let mut session = Session::new();
        let id = session
            .open_new(name, bytes)
            .map_err(|error| error.to_string())?;
        let info = session
            .get(id)
            .ok_or("The new PDF session could not be retained")?
            .info
            .clone();
        Ok(Self {
            session,
            id,
            info,
            source: None,
            request_tag: 0,
        })
    }

    pub fn load_page_source(&self, path: &Path) -> Result<PdfSource, String> {
        let bytes = Arc::new(read_bounded(path, MAX_PDF_BYTES)?);
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let pages = self
            .session
            .page_count_of(&name, &bytes)
            .map_err(|e| e.to_string())?;
        Ok(PdfSource { name, bytes, pages })
    }
    pub fn page_boxes(&self) -> Vec<[[f64; 4]; 5]> {
        self.session
            .get(self.id)
            .map(|doc| doc.page_boxes())
            .unwrap_or_default()
    }
    pub fn bookmark_boundaries(&self) -> Vec<(usize, String)> {
        self.session.bookmark_splits(self.id)
    }
    /// Export one part at a time. Existing outputs are never overwritten. If an
    /// operation fails, remove only outputs created by this operation.
    pub fn split_to_folder(&self, plan: SplitPlan, folder: &Path) -> Result<Vec<PathBuf>, String> {
        if !folder.is_dir() {
            return Err("Choose an existing output folder".into());
        }
        let count = self.info.pages.len();
        let mut titles = Vec::new();
        let by = match plan {
            SplitPlan::Pages(n) if n > 0 => pdfcraft_engine::SplitBy::PageCount(n),
            SplitPlan::Pages(_) => return Err("Pages per file must be at least 1".into()),
            SplitPlan::Before(pages) => pdfcraft_engine::SplitBy::Before(pages),
            SplitPlan::Bookmarks => {
                titles = self.bookmark_boundaries();
                if titles.is_empty() {
                    return Err("This document has no top-level bookmark boundaries".into());
                }
                pdfcraft_engine::SplitBy::Before(titles.iter().map(|(page, _)| *page).collect())
            }
            SplitPlan::Size(max) => {
                if max == 0 {
                    return Err("Choose a positive file size".into());
                }
                let mut cuts = Vec::new();
                let mut used = 0usize;
                for page in 0..count {
                    let bytes = self
                        .session
                        .extract(self.id, &[page])
                        .map_err(|e| e.to_string())?;
                    if used > 0 && used.saturating_add(bytes.len()) > max {
                        cuts.push(page);
                        used = 0;
                    }
                    used = used.saturating_add(bytes.len());
                }
                pdfcraft_engine::SplitBy::Before(cuts)
            }
        };
        let ranges = pdfcraft_engine::split_ranges(count, &by);
        if ranges.len() < 2 {
            return Err("Choose a split that creates at least two files".into());
        }
        if ranges.len() > 1000 {
            return Err(
                "Choose a larger part size; export at most 1,000 split files at once".into(),
            );
        }
        let name = self
            .session
            .get(self.id)
            .map(|doc| doc.name.as_str())
            .unwrap_or("Document.pdf");
        let stem = Path::new(name)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        let safe = |text: &str| {
            text.chars()
                .map(|c| {
                    if c.is_alphanumeric() || " -_.,()".contains(c) {
                        c
                    } else {
                        '_'
                    }
                })
                .take(120)
                .collect::<String>()
        };
        let paths: Vec<_> = ranges
            .iter()
            .map(|range| {
                let title = titles
                    .iter()
                    .find(|(page, _)| *page == range.start)
                    .map(|(_, title)| format!(" - {}", safe(title)))
                    .unwrap_or_default();
                folder.join(format!(
                    "{}{} (pages {}-{}).pdf",
                    safe(&stem),
                    title,
                    range.start + 1,
                    range.end
                ))
            })
            .collect();
        if let Some(path) = paths.iter().find(|path| path.exists()) {
            return Err(format!(
                "{} already exists; choose another folder",
                path.display()
            ));
        }
        let mut created = Vec::new();
        let mut total = 0u64;
        let result = (|| {
            for (range, path) in ranges.iter().zip(&paths) {
                let pages: Vec<_> = range.clone().collect();
                let bytes = self
                    .session
                    .extract(self.id, &pages)
                    .map_err(|e| e.to_string())?;
                total = total.saturating_add(bytes.len() as u64);
                if bytes.len() as u64 > MAX_PDF_BYTES || total > MAX_PDF_BYTES * 4 {
                    return Err(
                        "Split output exceeds the 512 MB operation limit; split a smaller range"
                            .to_string(),
                    );
                }
                write_new_file(path, &bytes)?;
                created.push(path.clone());
            }
            Ok(())
        })();
        if let Err(error) = result {
            for path in &created {
                let _ = std::fs::remove_file(path);
            }
            return Err(error);
        }
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_ranges_validate_bounds_and_deduplicate() {
        assert_eq!(parse_pages("1,3-5,3", 5).unwrap(), vec![0, 2, 3, 4]);
        for value in ["0", "2-1", "1-6", "", "1,", "1-2-3"] {
            assert!(parse_pages(value, 5).is_err(), "{value}");
        }
    }
    #[test]
    fn split_outputs_reopen_and_collisions_preserve_existing_files() {
        let engine = Session::new();
        let bytes = engine.create_blank(300., 500., 3).unwrap();
        let doc = PdfDocument::from_bytes("Source.pdf", bytes.as_ref().clone(), None).unwrap();
        let folder = std::env::temp_dir().join(format!(
            "polymath-split-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&folder).unwrap();
        let paths = doc.split_to_folder(SplitPlan::Pages(2), &folder).unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(
            PdfDocument::open(&paths[0], None)
                .unwrap()
                .info()
                .pages
                .len(),
            2
        );
        assert_eq!(
            PdfDocument::open(&paths[1], None)
                .unwrap()
                .info()
                .pages
                .len(),
            1
        );
        let before = std::fs::read(&paths[0]).unwrap();
        assert!(doc.split_to_folder(SplitPlan::Pages(2), &folder).is_err());
        assert_eq!(before, std::fs::read(&paths[0]).unwrap());
        assert!(!doc.dirty());
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn crop_and_password_changes_remain_undoable_and_save_as_encrypted_copies() {
        let engine = Session::new();
        let bytes = engine.create_blank(300., 500., 2).unwrap();
        let mut doc = PdfDocument::from_bytes("Source.pdf", bytes.as_ref().clone(), None).unwrap();
        doc.apply(Edit::SetPageBox {
            pages: vec![0],
            which: pdfcraft_engine::PageBox::Crop,
            spec: pdfcraft_engine::BoxSpec::Margins([10., 20., 30., 40.]),
        })
        .unwrap();
        assert_eq!(doc.info().pages[0].width, 260.);
        assert_eq!(doc.info().pages[0].height, 440.);
        doc.undo().unwrap();
        assert_eq!(doc.info().pages[0].width, 300.);
        let protection = pdfcraft_engine::Protection {
            open_password: Some("local-test-secret".into()),
            ..Default::default()
        };
        doc.apply(Edit::Protect(protection)).unwrap();
        let path = std::env::temp_dir().join(format!(
            "polymath-protected-{}-{}.pdf",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        doc.save_copy(&path).unwrap();
        assert!(PdfDocument::open(&path, None).is_err());
        assert_eq!(
            PdfDocument::open(&path, Some("local-test-secret"))
                .unwrap()
                .info()
                .pages
                .len(),
            2
        );
        std::fs::remove_file(path).unwrap();
    }
}
