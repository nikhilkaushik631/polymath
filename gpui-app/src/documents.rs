//! Renderer-independent Reader documents and tab lifecycle.
//!
//! Loading is separate from insertion so disk access can run on a worker.
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbaImage};
use std::{
    fs::File,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MAX_TEXT_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_IMAGE_BYTES: u64 = 256 * 1024 * 1024;
pub const MAX_IMAGE_PIXELS: u64 = 32_000_000;
pub const MAX_IMAGE_SIDE: u32 = 32_768;
pub const MAX_IMAGE_DECODE_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_PREVIEW_EDGE: u32 = 2400;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Text,
    Markdown,
    Table,
    Image,
    Pdf,
    Epub,
    Writer,
    Sheets,
    Slides,
    Audio,
    Video,
    Archive,
    Unsupported,
}

impl FileKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Source",
            Self::Markdown => "Markdown",
            Self::Table => "Table",
            Self::Image => "Image",
            Self::Pdf => "PDF",
            Self::Epub => "EPUB",
            Self::Writer => "Document",
            Self::Sheets => "Spreadsheet",
            Self::Slides => "Presentation",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Archive => "Archive",
            Self::Unsupported => "Unsupported file",
        }
    }

    pub fn for_path(path: &Path) -> Self {
        let ext = extension(path);
        match ext.as_str() {
            "txt" => Self::Text,
            "md" | "markdown" => Self::Markdown,
            "csv" | "tsv" => Self::Table,
            "pdf" => Self::Pdf,
            "epub" => Self::Epub,
            "docx" | "docm" | "dotx" | "dotm" | "doc" | "dot" | "odt" | "rtf" => Self::Writer,
            "xlsx" | "xlsm" | "xltx" | "xltm" | "xlsb" | "ods" => Self::Sheets,
            "pptx" | "potx" | "ppsx" | "deckcraft" => Self::Slides,
            "jpg" | "jpeg" | "png" | "tif" | "tiff" | "webp" | "jxl" | "bmp" | "gif" | "dng"
            | "heic" | "heif" | "psd" | "cr2" | "cr3" | "nef" | "arw" | "raf" | "rw2" | "orf"
            | "pef" | "srw" => Self::Image,
            "mp3" | "m4a" | "aac" | "wav" | "aiff" | "aif" | "caf" | "flac" | "ogg" | "opus" => {
                Self::Audio
            }
            "mp4" | "m4v" | "mov" | "webm" | "mkv" => Self::Video,
            "zip" | "rar" | "7z" => Self::Archive,
            _ if SOURCE_EXTENSIONS.contains(&ext.as_str()) => Self::Text,
            _ => Self::Unsupported,
        }
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

const SOURCE_EXTENSIONS: &[&str] = &[
    "py",
    "pyi",
    "js",
    "mjs",
    "cjs",
    "jsx",
    "ts",
    "tsx",
    "html",
    "htm",
    "css",
    "scss",
    "sass",
    "less",
    "json",
    "jsonl",
    "yaml",
    "yml",
    "toml",
    "xml",
    "svg",
    "rs",
    "go",
    "java",
    "kt",
    "swift",
    "c",
    "h",
    "cc",
    "cpp",
    "hpp",
    "cs",
    "fs",
    "fsx",
    "php",
    "rb",
    "pl",
    "lua",
    "dart",
    "r",
    "jl",
    "scala",
    "sql",
    "sh",
    "bash",
    "zsh",
    "fish",
    "ps1",
    "bat",
    "cmd",
    "tex",
    "mdx",
    "vue",
    "svelte",
    "astro",
    "graphql",
    "gql",
    "proto",
    "ini",
    "cfg",
    "conf",
    "properties",
    "gradle",
    "ipynb",
];

#[derive(Clone, Debug)]
pub enum DocumentContent {
    Epub(Arc<crate::epub_view::OpenedBook>),
    Text(Arc<str>),
    Pdf(Arc<Mutex<crate::pdf::PdfDocument>>),
    Archive(crate::utilities::Archive),
    Media,
    LockedPdf,
    Markdown {
        text: Arc<str>,
        pdf: Arc<Mutex<crate::pdf::PdfDocument>>,
    },
    /// Decoded once on the loading worker; the view must not reopen the source path.
    Image {
        bytes: u64,
        original_size: (u32, u32),
        pixels: Arc<RgbaImage>,
    },
}

#[derive(Clone, Debug)]
pub struct PreparedDocument {
    pub path: PathBuf,
    pub title: String,
    pub kind: FileKind,
    pub content: DocumentContent,
}

impl PreparedDocument {
    pub fn load(path: &Path) -> Result<Self, String> {
        let kind = FileKind::for_path(path);
        let ext = extension(path);
        let preview_image = matches!(
            ext.as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "webp"
                | "gif"
                | "bmp"
                | "tif"
                | "tiff"
                | "jxl"
                | "heic"
                | "heif"
                | "psd"
                | "dng"
                | "cr2"
                | "cr3"
                | "nef"
                | "arw"
                | "raf"
                | "rw2"
                | "orf"
                | "pef"
                | "srw"
        );
        if matches!(
            kind,
            FileKind::Pdf
                | FileKind::Epub
                | FileKind::Writer
                | FileKind::Sheets
                | FileKind::Slides
                | FileKind::Archive
                | FileKind::Audio
                | FileKind::Video
        ) {
            let canonical = path.canonicalize().map_err(|e| e.to_string())?;
            if !canonical.is_file() {
                return Err("Choose a regular file.".into());
            }
            let title = path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned();
            let content = match kind {
                FileKind::Epub => {
                    DocumentContent::Epub(Arc::new(crate::epub_view::OpenedBook::open(&canonical)?))
                }
                FileKind::Pdf => match crate::pdf::PdfDocument::open(&canonical, None) {
                    Ok(document) => DocumentContent::Pdf(Arc::new(Mutex::new(document))),
                    Err(error)
                        if error.contains("protected by a password")
                            || error.contains("password is incorrect") =>
                    {
                        DocumentContent::LockedPdf
                    }
                    Err(error) => return Err(error),
                },
                FileKind::Writer | FileKind::Sheets | FileKind::Slides => {
                    let bytes = crate::office::pdf_bytes(&canonical)?;
                    DocumentContent::Pdf(Arc::new(Mutex::new(crate::pdf::PdfDocument::from_bytes(
                        &title, bytes, None,
                    )?)))
                }
                FileKind::Archive => {
                    DocumentContent::Archive(crate::utilities::Archive::open(&canonical)?)
                }
                _ => DocumentContent::Media,
            };
            return Ok(Self {
                path: canonical,
                title,
                kind,
                content,
            });
        }
        if !matches!(kind, FileKind::Text | FileKind::Markdown | FileKind::Table)
            && !(kind == FileKind::Image && preview_image)
        {
            return Err(format!(
                "{} preview is not available in this GPUI build yet. Open this file in the existing Polymath app.",
                kind.label()
            ));
        }
        let canonical = path
            .canonicalize()
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        let file = File::open(&canonical)
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        let meta = file
            .metadata()
            .map_err(|e| format!("Could not inspect {}: {e}", path.display()))?;
        if !meta.is_file() {
            return Err(format!("{} is not a regular file", path.display()));
        }
        let limit = if kind == FileKind::Image {
            MAX_IMAGE_BYTES
        } else {
            MAX_TEXT_BYTES
        };
        if meta.len() > limit {
            return Err(format!(
                "{} exceeds the {} MB preview limit",
                path.display(),
                limit / 1024 / 1024
            ));
        }
        let content = if kind == FileKind::Image {
            let mut bytes = Vec::with_capacity(meta.len() as usize);
            file.take(MAX_IMAGE_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            if bytes.len() as u64 > MAX_IMAGE_BYTES {
                return Err("The file grew beyond the 256 MB image preview limit".into());
            }
            let (original_size, pixels) = if matches!(
                ext.as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp"
            ) {
                decode_image_preview(&bytes)?
            } else {
                let preview =
                    if lightcraft_codecs::sniff(&bytes).is_some_and(|format| format.is_raw()) {
                        Some(
                        lightcraft_raw::embedded_preview_covering(&bytes, MAX_PREVIEW_EDGE).ok_or(
                            "This camera RAW has no embedded preview. Open it in Images to edit.",
                        )?,
                    )
                    } else {
                        None
                    };
                let decoded = lightcraft_codecs::decode_thumbnail_with(
                    preview.as_deref().unwrap_or(&bytes),
                    &lightcraft_codecs::ThumbnailOptions {
                        max_edge: MAX_PREVIEW_EDGE,
                        min_embedded_edge: MAX_PREVIEW_EDGE,
                        max_pixels: MAX_IMAGE_PIXELS,
                    },
                )
                .map_err(|e| e.to_string())?;
                let orientation = lightcraft_geom::Orientation::from_exif(decoded.orientation);
                let original = if orientation.swaps_axes() {
                    (decoded.source_height, decoded.source_width)
                } else {
                    (decoded.source_width, decoded.source_height)
                };
                let upright = decoded.image.into_oriented(orientation);
                let rgba = upright.data.into_iter().flatten().collect::<Vec<_>>();
                let pixels = RgbaImage::from_raw(
                    u32::try_from(upright.width).map_err(|_| "Invalid image width")?,
                    u32::try_from(upright.height).map_err(|_| "Invalid image height")?,
                    rgba,
                )
                .ok_or("Invalid decoded image dimensions")?;
                (original, pixels)
            };
            DocumentContent::Image {
                bytes: bytes.len() as u64,
                original_size,
                pixels: Arc::new(pixels),
            }
        } else {
            // Bound the actual read too: the file could grow after metadata was checked.
            let mut bytes = Vec::with_capacity(meta.len() as usize);
            file.take(MAX_TEXT_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            if bytes.len() as u64 > MAX_TEXT_BYTES {
                return Err("The file grew beyond the 16 MB text preview limit".into());
            }
            let text: Arc<str> = Arc::from(decode_text(&bytes)?);
            if kind == FileKind::Markdown {
                let doc = wordcraft_engine::io::open_bytes(&path.to_string_lossy(), &bytes)?;
                let pdf_bytes = wordcraft_engine::io::save_bytes("preview.pdf", &doc)?;
                let pdf = crate::pdf::PdfDocument::from_bytes("Markdown preview", pdf_bytes, None)?;
                DocumentContent::Markdown {
                    text,
                    pdf: Arc::new(Mutex::new(pdf)),
                }
            } else {
                DocumentContent::Text(text)
            }
        };
        let title = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        Ok(Self {
            path: canonical,
            title,
            kind,
            content,
        })
    }
}

fn decode_image_preview(bytes: &[u8]) -> Result<((u32, u32), RgbaImage), String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("Could not inspect image: {e}"))?;
    if !matches!(
        reader.format(),
        Some(
            ImageFormat::Png
                | ImageFormat::Jpeg
                | ImageFormat::WebP
                | ImageFormat::Gif
                | ImageFormat::Bmp
        )
    ) {
        return Err(
            "This file does not contain a supported PNG, JPEG, WebP, GIF or BMP image".into(),
        );
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    // The decoder's allocation limit is best-effort. Explicit dimensions,
    // pixel-count and output-byte checks below bound our own pixel buffers.
    limits.max_alloc = Some(MAX_IMAGE_DECODE_BYTES);
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .map_err(|e| format!("Could not decode image within preview limits: {e}"))?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS {
        return Err(
            "The image exceeds the 32 megapixel preview limit or has empty dimensions".into(),
        );
    }
    if decoder.total_bytes() > MAX_IMAGE_DECODE_BYTES {
        return Err("The decoded image exceeds the 128 MB preview limit".into());
    }
    let orientation = decoder
        .orientation()
        .map_err(|e| format!("Could not read image orientation: {e}"))?;
    let decoded =
        DynamicImage::from_decoder(decoder).map_err(|e| format!("Could not decode image: {e}"))?;
    // Shrink before rotation, which otherwise can allocate a second full-size buffer.
    let mut preview = if width > MAX_PREVIEW_EDGE || height > MAX_PREVIEW_EDGE {
        let thumbnail = decoded.thumbnail(MAX_PREVIEW_EDGE, MAX_PREVIEW_EDGE);
        drop(decoded);
        thumbnail
    } else {
        decoded
    };
    preview.apply_orientation(orientation);
    use image::metadata::Orientation;
    let original_size = match orientation {
        Orientation::Rotate90
        | Orientation::Rotate270
        | Orientation::Rotate90FlipH
        | Orientation::Rotate270FlipH => (height, width),
        _ => (width, height),
    };
    Ok((original_size, preview.into_rgba8()))
}

#[derive(Clone, Debug)]
pub struct DocumentTab {
    pub id: TabId,
    pub path: PathBuf,
    pub title: String,
    pub kind: FileKind,
    pub content: DocumentContent,
    pub dirty: bool,
    /// Generated in memory, with no source file to restore or favorite.
    pub generated: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseResult {
    Closed,
    NeedsConfirmation,
    NotFound,
}

#[derive(Default)]
pub struct DocumentStore {
    tabs: Vec<DocumentTab>,
    active: Option<TabId>,
    next_id: u64,
}

impl DocumentStore {
    pub fn tabs(&self) -> &[DocumentTab] {
        &self.tabs
    }

    pub fn active(&self) -> Option<&DocumentTab> {
        self.active
            .and_then(|id| self.tabs.iter().find(|tab| tab.id == id))
    }

    pub fn open(&mut self, path: &Path) -> Result<TabId, String> {
        self.insert(PreparedDocument::load(path)?)
    }

    pub fn insert(&mut self, document: PreparedDocument) -> Result<TabId, String> {
        self.insert_document(document, false)
    }

    pub fn insert_generated(
        &mut self,
        title: String,
        content: DocumentContent,
    ) -> Result<TabId, String> {
        self.insert_document(
            PreparedDocument {
                path: PathBuf::new(),
                title,
                kind: FileKind::Pdf,
                content,
            },
            true,
        )
    }

    fn insert_document(
        &mut self,
        document: PreparedDocument,
        generated: bool,
    ) -> Result<TabId, String> {
        if !generated {
            if let Some(tab) = self
                .tabs
                .iter()
                .find(|tab| !tab.generated && tab.path == document.path)
            {
                self.active = Some(tab.id);
                return Ok(tab.id);
            }
        }
        let next = self
            .next_id
            .checked_add(1)
            .ok_or("Too many document tabs have been opened")?;
        let id = TabId(next);
        self.tabs.push(DocumentTab {
            id,
            path: document.path,
            title: document.title,
            kind: document.kind,
            content: document.content,
            dirty: generated,
            generated,
        });
        self.next_id = next;
        self.active = Some(id);
        Ok(id)
    }

    pub fn select(&mut self, id: TabId) -> bool {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.active = Some(id);
            true
        } else {
            false
        }
    }

    pub fn mark_dirty(&mut self, id: TabId, dirty: bool) -> bool {
        if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.dirty = dirty;
            true
        } else {
            false
        }
    }

    pub fn dirty_tabs(&self) -> Vec<TabId> {
        self.tabs
            .iter()
            .filter(|tab| tab.dirty)
            .map(|tab| tab.id)
            .collect()
    }

    pub fn close(&mut self, id: TabId) -> CloseResult {
        match self.tabs.iter().find(|tab| tab.id == id) {
            Some(tab) if tab.dirty => CloseResult::NeedsConfirmation,
            Some(_) => self.discard_and_close(id),
            None => CloseResult::NotFound,
        }
    }

    /// Call only after the owner explicitly chooses to discard unsaved changes.
    pub fn discard_and_close(&mut self, id: TabId) -> CloseResult {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return CloseResult::NotFound;
        };
        self.tabs.remove(index);
        if self.active == Some(id) {
            self.active = self
                .tabs
                .get(index)
                .or_else(|| self.tabs.last())
                .map(|tab| tab.id);
        }
        CloseResult::Closed
    }
}

fn decode_text(bytes: &[u8]) -> Result<String, String> {
    let text = if let Some(rest) = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]) {
        std::str::from_utf8(rest)
            .map(str::to_owned)
            .map_err(|_| "The file is not valid UTF-8 text".to_owned())?
    } else if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
        decode_utf16(rest, true)?
    } else if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
        decode_utf16(rest, false)?
    } else {
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| "The file is not UTF-8 or UTF-16 text".to_owned())?
    };
    if text.contains('\0') {
        return Err("This looks like a binary file, not source text".into());
    }
    Ok(text)
}

fn decode_utf16(bytes: &[u8], little: bool) -> Result<String, String> {
    if !bytes.len().is_multiple_of(2) {
        return Err("The UTF-16 file has an incomplete final character".into());
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| {
            if little {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            }
        })
        .collect();
    String::from_utf16(&units).map_err(|_| "The file contains invalid UTF-16 text".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SERIAL: AtomicU64 = AtomicU64::new(0);

    struct Files(PathBuf);
    impl Files {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "polymath-gpui-documents-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn write(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        }
    }
    impl Drop for Files {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn generated_documents_have_distinct_tabs_and_guard_unsaved_work() {
        let mut store = DocumentStore::default();
        let content = DocumentContent::Text(Arc::from("generated fixture"));
        let first = store
            .insert_generated("Combined.pdf".into(), content.clone())
            .unwrap();
        let second = store
            .insert_generated("Combined.pdf".into(), content)
            .unwrap();
        assert_ne!(first, second);
        assert_eq!(store.tabs().len(), 2);
        assert!(
            store
                .tabs()
                .iter()
                .all(|tab| tab.generated && tab.path.as_os_str().is_empty())
        );
        assert_eq!(store.close(first), CloseResult::NeedsConfirmation);
        store.mark_dirty(first, false);
        assert_eq!(store.close(first), CloseResult::Closed);
        assert_eq!(store.dirty_tabs(), vec![second]);
    }

    #[test]
    fn decodes_utf8_and_both_utf16_boms_without_altering_content() {
        let text = "A café\r\n東京 🦀";
        assert_eq!(decode_text(text.as_bytes()).unwrap(), text);
        let mut utf8 = vec![0xef, 0xbb, 0xbf];
        utf8.extend_from_slice(text.as_bytes());
        assert_eq!(decode_text(&utf8).unwrap(), text);
        for little in [true, false] {
            let mut encoded = if little {
                vec![0xff, 0xfe]
            } else {
                vec![0xfe, 0xff]
            };
            for unit in text.encode_utf16() {
                encoded.extend(if little {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                });
            }
            assert_eq!(decode_text(&encoded).unwrap(), text);
        }
    }

    #[test]
    fn rejects_binary_invalid_utf8_and_incomplete_utf16() {
        for bytes in [
            &b"a\0b"[..],
            &[0xff],
            &[0xff, 0xfe, 0x61],
            &[0xfe, 0xff, 0xd8, 0x00],
        ] {
            assert!(decode_text(bytes).is_err());
        }
    }

    #[test]
    fn opening_failure_preserves_active_tab_and_existing_contents() {
        let files = Files::new();
        let good = files.write("a.txt", b"keep this");
        let binary = files.write("bad.rs", b"\0binary");
        let mut store = DocumentStore::default();
        let id = store.open(&good).unwrap();
        assert!(store.open(&binary).is_err());
        assert!(store.open(&files.0.join("missing.txt")).is_err());
        assert!(store.open(&files.write("not-ready.pdf", b"%PDF")).is_err());
        assert_eq!(store.tabs().len(), 1);
        assert_eq!(store.active().unwrap().id, id);
        assert!(
            matches!(&store.active().unwrap().content, DocumentContent::Text(t) if t.as_ref() == "keep this")
        );
    }

    #[test]
    fn duplicate_open_selects_existing_tab_and_close_preserves_stable_ids() {
        let files = Files::new();
        let a = files.write("a.txt", b"a");
        let b = files.write("b.txt", b"b");
        let mut store = DocumentStore::default();
        let first = store.open(&a).unwrap();
        let second = store.open(&b).unwrap();
        assert_eq!(store.open(&a).unwrap(), first);
        assert_eq!(store.tabs().len(), 2);
        assert_eq!(store.close(first), CloseResult::Closed);
        assert_eq!(store.active().unwrap().id, second);
        let third = store.open(&a).unwrap();
        assert!(third.0 > second.0);
        assert!(!store.select(first));
        assert_eq!(store.active().unwrap().id, third);
    }

    #[test]
    fn dirty_close_requires_explicit_discard_even_for_inactive_tabs() {
        let files = Files::new();
        let mut store = DocumentStore::default();
        let dirty = store.open(&files.write("a.txt", b"a")).unwrap();
        store.mark_dirty(dirty, true);
        let active = store.open(&files.write("b.txt", b"b")).unwrap();
        assert_eq!(store.close(dirty), CloseResult::NeedsConfirmation);
        assert_eq!(store.active().unwrap().id, active);
        assert_eq!(store.dirty_tabs(), vec![dirty]);
        assert_eq!(store.discard_and_close(dirty), CloseResult::Closed);
        assert!(store.dirty_tabs().is_empty());
        assert_eq!(store.close(active), CloseResult::Closed);
        assert!(store.active().is_none());
    }

    #[test]
    fn oversized_text_is_rejected_before_loading() {
        let files = Files::new();
        let path = files.write("large.txt", b"");
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(MAX_TEXT_BYTES + 1)
            .unwrap();
        assert!(PreparedDocument::load(&path).unwrap_err().contains("16 MB"));
    }

    #[test]
    fn classifies_known_formats_without_treating_unsupported_files_as_text() {
        assert_eq!(FileKind::for_path(Path::new("PAGE.PDF")), FileKind::Pdf);
        assert_eq!(FileKind::for_path(Path::new("BOOK.EPUB")), FileKind::Epub);
        assert_eq!(FileKind::for_path(Path::new("photo.NEF")), FileKind::Image);
        assert_eq!(FileKind::for_path(Path::new("code.TSX")), FileKind::Text);
        assert_eq!(FileKind::for_path(Path::new("sheet.csv")), FileKind::Table);
        assert_eq!(
            FileKind::for_path(Path::new("program.exe")),
            FileKind::Unsupported
        );
    }

    #[test]
    fn tiff_preview_uses_existing_codec_without_changing_original() {
        let files = Files::new();
        let mut bytes = b"II\x2a\x00\x08\x00\x00\x00".to_vec();
        bytes.extend_from_slice(&9_u16.to_le_bytes());
        for (tag, kind, value) in [
            (256_u16, 4_u16, 1_u32),
            (257, 4, 1),
            (258, 3, 8),
            (259, 3, 1),
            (262, 3, 1),
            (273, 4, 122),
            (277, 3, 1),
            (278, 4, 1),
            (279, 4, 1),
        ] {
            bytes.extend_from_slice(&tag.to_le_bytes());
            bytes.extend_from_slice(&kind.to_le_bytes());
            bytes.extend_from_slice(&1_u32.to_le_bytes());
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.push(128);
        let path = files.write("gray.tiff", &bytes);
        let preview = PreparedDocument::load(&path).unwrap();
        assert!(matches!(
            preview.content,
            DocumentContent::Image {
                original_size: (1, 1),
                ..
            }
        ));
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }

    #[test]
    fn jpeg_exif_rotation_is_applied_to_pixels_and_reported_dimensions() {
        let image = image::RgbImage::from_fn(3, 2, |x, y| {
            image::Rgb([(x * 70) as u8, (y * 120) as u8, 40])
        });
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95)
            .encode_image(&image)
            .unwrap();
        let (_, unrotated) = decode_image_preview(&jpeg).unwrap();
        let exif = [
            b'E', b'x', b'i', b'f', 0, 0, b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0,
            0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
        ];
        let mut rotated_jpeg = jpeg[..2].to_vec();
        rotated_jpeg.extend_from_slice(&[0xff, 0xe1, 0, 34]);
        rotated_jpeg.extend_from_slice(&exif);
        rotated_jpeg.extend_from_slice(&jpeg[2..]);
        let (size, rotated) = decode_image_preview(&rotated_jpeg).unwrap();
        assert_eq!(size, (2, 3));
        assert_eq!(rotated, image::imageops::rotate90(&unrotated));
    }

    #[test]
    fn image_preview_is_bounded_and_source_pixels_are_not_modified() {
        let files = Files::new();
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(
            2600,
            1300,
            image::Rgba([120, 60, 20, 80]),
        ));
        let mut png = Cursor::new(Vec::new());
        image.write_to(&mut png, ImageFormat::Png).unwrap();
        let path = files.write("wide.png", png.get_ref());
        let document = PreparedDocument::load(&path).unwrap();
        match document.content {
            DocumentContent::Image {
                original_size,
                pixels,
                ..
            } => {
                assert_eq!(original_size, (2600, 1300));
                assert_eq!(pixels.dimensions(), (2400, 1200));
                assert_eq!(pixels.get_pixel(0, 0).0, [120, 60, 20, 80]);
            }
            _ => panic!("expected decoded image"),
        }
        assert_eq!(std::fs::read(path).unwrap(), png.into_inner());
    }

    #[test]
    fn oversized_image_header_and_corrupt_image_leave_existing_tab_untouched() {
        let files = Files::new();
        let mut store = DocumentStore::default();
        let active = store.open(&files.write("keep.txt", b"keep")).unwrap();
        // Valid BMP header with no pixel payload: the pixel-count guard must
        // reject it before trying to allocate/read the declared 108 MB image.
        let mut bmp = vec![0_u8; 54];
        bmp[0..2].copy_from_slice(b"BM");
        bmp[2..6].copy_from_slice(&(108_000_054_u32).to_le_bytes());
        bmp[10..14].copy_from_slice(&54_u32.to_le_bytes());
        bmp[14..18].copy_from_slice(&40_u32.to_le_bytes());
        bmp[18..22].copy_from_slice(&6000_i32.to_le_bytes());
        bmp[22..26].copy_from_slice(&6000_i32.to_le_bytes());
        bmp[26..28].copy_from_slice(&1_u16.to_le_bytes());
        bmp[28..30].copy_from_slice(&24_u16.to_le_bytes());
        assert!(
            store
                .open(&files.write("huge.bmp", &bmp))
                .unwrap_err()
                .contains("32 megapixel")
        );
        assert!(
            store
                .open(&files.write("broken.png", b"not an image"))
                .is_err()
        );
        assert_eq!(store.active().unwrap().id, active);
        assert_eq!(store.tabs().len(), 1);
    }
}
