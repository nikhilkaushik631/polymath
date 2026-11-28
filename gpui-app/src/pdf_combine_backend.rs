//! Local Combine Files inputs, converted once and shared by ordered-list history.
use super::*;

#[derive(Clone)]
pub struct CombineSource {
    pub name: String,
    pub path: PathBuf,
    pub bytes: Arc<Vec<u8>>,
    pub pages: usize,
    pub original_size: u64,
    pub modified: Option<std::time::SystemTime>,
    pub problem: Option<String>,
    pub encrypted: bool,
    password: Option<String>,
}
impl CombineSource {
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = Arc::new(read_bounded(path, MAX_PDF_BYTES)?);
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let metadata = std::fs::metadata(path).map_err(|error| error.to_string())?;
        let kind = pdfcraft_engine::source_kind(&name, &raw)
            .ok_or_else(|| format!("{name}: choose a PDF, image, or text file"))?;
        let bytes = if matches!(kind, pdfcraft_engine::SourceKind::Pdf) {
            raw
        } else {
            Session::new()
                .convert_to_pdf(&name, &raw)
                .map_err(|error| error.to_string())?
                .1
        };
        if bytes.len() as u64 > MAX_PDF_BYTES {
            return Err(format!(
                "{name}: the converted PDF exceeds the 128 MB limit"
            ));
        }
        let problem = pdfcraft_engine::combine_source_check(&bytes, None)
            .err()
            .map(|error| error.to_string());
        let info = pdfcraft_render::inspect(bytes.clone(), None).ok();
        let pages = info
            .as_ref()
            .map(|info| info.pages.len())
            .or_else(|| pdfcraft_engine::source_page_count(&bytes, None))
            .unwrap_or(0);
        let encrypted = info.as_ref().is_some_and(|info| info.encrypted)
            || problem
                .as_ref()
                .is_some_and(|problem| problem.contains("password"));
        Ok(Self {
            name,
            path: path.to_path_buf(),
            bytes,
            pages,
            original_size: metadata.len(),
            modified: metadata.modified().ok(),
            problem,
            encrypted,
            password: None,
        })
    }
    pub fn unlock(&self, password: String) -> Result<Self, String> {
        pdfcraft_engine::combine_source_check(&self.bytes, Some(&password))
            .map_err(|error| error.to_string())?;
        let pages = pdfcraft_engine::source_page_count(&self.bytes, Some(&password))
            .ok_or("Could not read the unlocked PDF pages")?;
        let mut source = self.clone();
        source.pages = pages;
        source.problem = None;
        source.password = Some(password);
        source.encrypted = true;
        Ok(source)
    }
}
impl PdfDocument {
    pub fn combine_sources(
        name: &str,
        sources: &[(Arc<CombineSource>, String)],
    ) -> Result<Self, String> {
        if sources.is_empty() {
            return Err("Add at least one file".into());
        }
        let mut total = 0u64;
        for (source, range) in sources {
            total = total.saturating_add(source.bytes.len() as u64);
            if total > MAX_PDF_BYTES * 2 {
                return Err("The combined inputs exceed the 256 MB operation limit".into());
            }
            if let Some(problem) = &source.problem {
                return Err(format!("{}: {problem}", source.name));
            }
            if !range.trim().is_empty() {
                parse_pages(range, source.pages)?;
            }
        }
        let inputs: Vec<_> = sources
            .iter()
            .map(|(source, range)| {
                (
                    source.name.clone(),
                    source.bytes.clone(),
                    if range.trim().is_empty() || range.trim().eq_ignore_ascii_case("all") {
                        None
                    } else {
                        Some(range.clone())
                    },
                )
            })
            .collect();
        let passwords: Vec<_> = sources
            .iter()
            .map(|(source, _)| source.password.as_deref())
            .collect();
        let bytes = Session::new()
            .combine_unlocked(&inputs, &passwords)
            .map_err(|error| error.to_string())?;
        Self::from_created(name, bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combine_respects_source_order_ranges_and_unsaved_dirty_state() {
        let folder = std::env::temp_dir().join(format!(
            "polymath-combine-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&folder).unwrap();
        let a = folder.join("a.pdf");
        let b = folder.join("b.txt");
        std::fs::write(
            &a,
            Session::new()
                .create_blank(300., 500., 3)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        std::fs::write(&b, "Second source text").unwrap();
        let source = Arc::new(CombineSource::load(&a).unwrap());
        let text = Arc::new(CombineSource::load(&b).unwrap());
        let combined = PdfDocument::combine_sources(
            "Combined.pdf",
            &[(source, "2".into()), (text, String::new())],
        )
        .unwrap();
        assert_eq!(combined.info().pages.len(), 2);
        assert!(combined.dirty());
        assert!(combined.source.is_none());
        assert_eq!(combined.info().pages[0].width, 300.);
        assert_eq!(combined.info().pages[1].width, 612.);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
