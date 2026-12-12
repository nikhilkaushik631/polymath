//! Typed UI state only. Opaque identifiers are supplied by an authorized host picker.
use polymath_file_tools as core;
use std::collections::{BTreeMap, BTreeSet};
use zeroize::{Zeroize, Zeroizing};

pub const MAX_FILES: usize = 100_000;
pub const MAX_TEXT: usize = 1024 * 1024;
pub const MAX_PREVIEW_ROWS: usize = 256;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Hash,
    Compare,
    Size,
    Folder,
    Hex,
    Zip,
}
impl Route {
    pub fn id(self) -> &'static str {
        match self {
            Self::Hash => "file-hash",
            Self::Compare => "file-compare",
            Self::Size => "file-size-analyzer",
            Self::Folder => "folder-inspector",
            Self::Hex => "hex-viewer",
            Self::Zip => "zip-create",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Hash => "File Hash",
            Self::Compare => "Compare Files",
            Self::Size => "File Size Analyzer",
            Self::Folder => "Folder Overview",
            Self::Hex => "Hex Viewer",
            Self::Zip => "ZIP Archive",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileId(pub u64);
#[derive(Clone, Debug)]
pub struct SelectedFile {
    pub id: FileId,
    pub name: String,
    pub logical_bytes: u64,
    pub directory: bool,
    pub issue: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashMode {
    Files,
    Text,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Hex,
    Base64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryMode {
    Largest,
    Type,
    Folder,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZipMode {
    Create,
    Extract,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtractionOutput {
    Folder,
    Zip,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchMode {
    Auto,
    Hex,
    Text,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DumpScope {
    Page,
    Range,
    Full,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionTarget {
    Batch,
    CompareA,
    CompareB,
    Hex,
    Archive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    Archive,
    Metadata(SummaryMode),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterRequest {
    pub source: Ticket,
    pub generation: u64,
    pub kind: FilterKind,
    pub query: String,
}
#[derive(Clone, Debug)]
pub struct Progress {
    pub phase: String,
    pub file: Option<FileId>,
    pub processed: u64,
    pub total: Option<u64>,
    pub completed_files: usize,
    pub discovered: usize,
    pub cancelling: bool,
}
#[derive(Clone, Debug)]
pub struct HashRecord {
    pub file: FileId,
    pub result: Result<core::streams::HashResult, String>,
}
#[derive(Clone, Debug)]
pub struct InspectorField {
    pub label: &'static str,
    pub exact: String,
}
#[derive(Clone, Debug)]
pub struct HexResult {
    pub window: core::hex::Window,
    pub search: Option<core::hex::SearchResult>,
    pub inspector: Vec<InspectorField>,
    pub selected: Option<u64>,
}
#[derive(Clone, Debug)]
pub struct MetadataResult {
    pub summary: core::metadata::Summary,
    pub empty_directories: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct Publication {
    pub destination: String,
    pub warning: Option<String>,
    pub bytes: u64,
    pub complete: usize,
    pub failed: usize,
    pub skipped: usize,
}
#[derive(Clone, Debug)]
pub enum ResultSet {
    Hashes(Vec<HashRecord>),
    TextHash(core::streams::HashResult),
    Compare(core::streams::CompareResult),
    Metadata(MetadataResult),
    Hex(HexResult),
    Archive(Vec<core::archive::ArchiveEntry>),
    Published(Publication),
}
impl ResultSet {
    fn bounded(&self) -> bool {
        match self {
            Self::Hashes(rows) => rows.len() <= MAX_FILES,
            Self::Metadata(report) => {
                report.summary.largest_files.len() <= MAX_FILES
                    && report.summary.types.len() <= MAX_FILES
                    && report.summary.folders.len() <= MAX_FILES
                    && report.errors.len() <= MAX_FILES
            }
            Self::Hex(report) => {
                report.window.bytes.len() <= core::MAX_WINDOW_BYTES
                    && report.inspector.len() <= 32
                    && report
                        .search
                        .as_ref()
                        .is_none_or(|s| s.offsets.len() <= 1000)
            }
            Self::Archive(rows) => rows.len() <= MAX_FILES,
            _ => true,
        }
    }
}
/// Owned secret allocations are zeroized on clear, replacement, or drop.
/// Intentionally has no Debug, Display, Serialize, or inspection implementation.
#[derive(Clone)]
pub struct SecretKey(Zeroizing<String>);
impl Default for SecretKey {
    fn default() -> Self {
        Self(Zeroizing::new(String::new()))
    }
}
impl From<&str> for SecretKey {
    fn from(value: &str) -> Self {
        Self(Zeroizing::new(value.to_owned()))
    }
}
impl From<String> for SecretKey {
    fn from(value: String) -> Self {
        Self(Zeroizing::new(value))
    }
}
impl std::ops::Deref for SecretKey {
    type Target = String;
    fn deref(&self) -> &String {
        &self.0
    }
}
impl std::ops::DerefMut for SecretKey {
    fn deref_mut(&mut self) -> &mut String {
        &mut self.0
    }
}
impl SecretKey {
    pub fn clear(&mut self) {
        self.0.zeroize();
    }
}
// Deliberately no Debug/Serialize implementation: text HMAC secret is transient.
pub struct HashDraft {
    pub mode: HashMode,
    pub text: String,
    pub hmac: bool,
    pub secret: SecretKey,
    pub encoding: Encoding,
    pub uppercase: bool,
    pub expected: String,
    pub algorithm: usize,
    pub expanded: Option<FileId>,
}
pub struct HexDraft {
    pub bytes_per_row: usize,
    pub jump: String,
    pub query: String,
    pub mode: SearchMode,
    pub hit: usize,
    pub dump: DumpScope,
    pub range_start: String,
    pub range_end: String,
}
pub struct ZipDraft {
    pub mode: ZipMode,
    pub name: String,
    pub level: i64,
    pub filter: String,
    pub selected: BTreeSet<usize>,
    pub output: ExtractionOutput,
    pub expansion_budget: String,
    pub selected_bytes: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmation {
    Clear,
    HashText,
    CloseHex,
    CloseArchive,
    SwitchZip(ZipMode),
}
pub struct State {
    pub route: Route,
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
    pub files: Vec<SelectedFile>,
    pub compare_a: Option<SelectedFile>,
    pub compare_b: Option<SelectedFile>,
    pub hex_file: Option<SelectedFile>,
    pub archive_file: Option<SelectedFile>,
    pub result: Option<ResultSet>,
    pub result_source: Option<Ticket>,
    pub publication: Option<Publication>,
    pub hash_inactive_result: Option<ResultSet>,
    pub hash_inactive_source: Option<Ticket>,
    pub zip_inactive_result: Option<ResultSet>,
    pub zip_inactive_source: Option<Ticket>,
    pub file_index: BTreeMap<FileId, usize>,
    pub job: Option<(Ticket, Progress)>,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub hash: HashDraft,
    pub hex: HexDraft,
    pub zip: ZipDraft,
    pub summary: SummaryMode,
    pub search: String,
    pub confirmation: Option<Confirmation>,
    pub dirty: bool,
    // Host-side prefiltered indices keep per-frame work independent of 100k rows.
    pub filter_generation: u64,
    pub filter_request: Option<FilterRequest>,
    pub filter_ready: bool,
    pub filter_error: Option<String>,
    pub filtered_archive: Vec<usize>,
    pub filtered_metadata: Vec<usize>,
}
impl State {
    pub fn new(route: Route, instance: u64) -> Self {
        Self {
            route,
            instance,
            revision: 0,
            generation: 0,
            files: Vec::new(),
            compare_a: None,
            compare_b: None,
            hex_file: None,
            archive_file: None,
            result: None,
            result_source: None,
            publication: None,
            hash_inactive_result: None,
            hash_inactive_source: None,
            zip_inactive_result: None,
            zip_inactive_source: None,
            file_index: BTreeMap::new(),
            job: None,
            error: None,
            notice: None,
            hash: HashDraft {
                mode: HashMode::Files,
                text: String::new(),
                hmac: false,
                secret: SecretKey::default(),
                encoding: Encoding::Hex,
                uppercase: false,
                expected: String::new(),
                algorithm: 0,
                expanded: None,
            },
            hex: HexDraft {
                bytes_per_row: 16,
                jump: "0".into(),
                query: String::new(),
                mode: SearchMode::Auto,
                hit: 0,
                dump: DumpScope::Page,
                range_start: "0".into(),
                range_end: "0".into(),
            },
            zip: ZipDraft {
                mode: ZipMode::Create,
                name: "archive".into(),
                level: 6,
                filter: String::new(),
                selected: BTreeSet::new(),
                output: ExtractionOutput::Folder,
                expansion_budget: "10737418240".into(),
                selected_bytes: Some(0),
            },
            summary: if route == Route::Folder {
                SummaryMode::Type
            } else {
                SummaryMode::Largest
            },
            search: String::new(),
            confirmation: None,
            dirty: false,
            filter_generation: 0,
            filter_request: None,
            filter_ready: false,
            filter_error: None,
            filtered_archive: Vec::new(),
            filtered_metadata: Vec::new(),
        }
    }
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn current_ticket(&self) -> Ticket {
        Ticket {
            instance: self.instance,
            revision: self.revision,
            generation: self.generation,
        }
    }
    pub fn changed(&mut self) -> Result<(), String> {
        self.revision = self
            .revision
            .checked_add(1)
            .ok_or("Draft revision exhausted; reopen this tool.")?;
        self.result = None;
        self.result_source = None;
        self.filter_request = None;
        self.filter_ready = false;
        self.filter_error = None;
        self.publication = None;
        self.error = None;
        self.dirty = true;
        Ok(())
    }
    pub fn begin(&mut self) -> Result<Ticket, String> {
        if self.busy() {
            return Err("Cancel current work before starting another operation.".into());
        }
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or("Operation generation exhausted.")?;
        let ticket = self.current_ticket();
        self.job = Some((
            ticket,
            Progress {
                phase: "Queued".into(),
                file: None,
                processed: 0,
                total: None,
                completed_files: 0,
                discovered: 0,
                cancelling: false,
            },
        ));
        self.error = None;
        Ok(ticket)
    }
    pub fn update_progress(&mut self, ticket: Ticket, progress: Progress) -> bool {
        if self.current_ticket() != ticket || self.job.as_ref().is_none_or(|(t, _)| *t != ticket) {
            return false;
        }
        self.job = Some((ticket, progress));
        true
    }
    pub fn accept(&mut self, ticket: Ticket, result: Result<ResultSet, String>) -> bool {
        if self.job.as_ref().is_none_or(|(t, _)| *t != ticket) {
            return false;
        }
        // A matching retired source still owns this job slot, but may not publish.
        self.job = None;
        if ticket != self.current_ticket() {
            return false;
        }
        match result {
            Ok(mut value) if value.bounded() => {
                if let ResultSet::Hashes(incoming) = &mut value {
                    let mut seen = BTreeSet::new();
                    if incoming.iter().any(|row| {
                        !self.file_index.contains_key(&row.file) || !seen.insert(row.file)
                    }) {
                        self.error = Some("Hash result did not match the selected files.".into());
                        return true;
                    }
                    // begin() retains only results from the current source revision. A retry
                    // replaces its own row while preserving other completed file results.
                    if self.result_source.is_some_and(|source| {
                        source.instance == ticket.instance && source.revision == ticket.revision
                    }) && let Some(ResultSet::Hashes(previous)) = self.result.take()
                    {
                        let mut merged: BTreeMap<_, _> =
                            previous.into_iter().map(|row| (row.file, row)).collect();
                        for row in incoming.drain(..) {
                            merged.insert(row.file, row);
                        }
                        *incoming = self
                            .files
                            .iter()
                            .filter_map(|file| merged.remove(&file.id))
                            .collect();
                    }
                }
                if let ResultSet::Archive(entries) = &value {
                    self.zip.selected = entries
                        .iter()
                        .filter(|e| !e.directory && !e.encrypted && e.unavailable.is_none())
                        .map(|e| e.index)
                        .collect();
                    self.filtered_archive = (0..entries.len()).collect();
                    self.zip.selected_bytes = entries
                        .iter()
                        .filter(|e| self.zip.selected.contains(&e.index))
                        .try_fold(0u64, |n, e| n.checked_add(e.size));
                }
                if let ResultSet::Metadata(report) = &value {
                    self.filtered_metadata = (0..report.summary.largest_files.len()).collect();
                }
                if let ResultSet::Published(publication) = value {
                    self.publication = Some(publication);
                } else {
                    self.filter_request = None;
                    self.filter_ready = false;
                    self.filter_error = None;
                    self.result = Some(value);
                    self.result_source = Some(ticket);
                }
                self.error = None;
            }
            Ok(_) => {
                self.result = None;
                self.result_source = None;
                self.error = Some("Result exceeded the bounded preview contract.".into());
            }
            Err(error) => {
                self.result = None;
                self.result_source = None;
                self.error = Some(error);
            }
        }
        true
    }
    pub fn cancelled(&mut self, ticket: Ticket) -> bool {
        if self.job.as_ref().is_none_or(|(t, _)| *t != ticket) {
            return false;
        }
        // A matching retired source still owns this job slot, but may not publish.
        self.job = None;
        if ticket != self.current_ticket() {
            return false;
        }
        self.notice = Some("Cancelled. Inputs were kept.".into());
        true
    }
    pub fn selected_bytes(&self) -> Option<u64> {
        self.zip.selected_bytes
    }
    pub fn select_member(&mut self, index: usize, selected: bool) {
        let Some(ResultSet::Archive(entries)) = &self.result else {
            return;
        };
        let Some(entry) = entries.get(index).filter(|e| e.index == index) else {
            return;
        };
        if entry.encrypted || entry.unavailable.is_some() {
            return;
        }
        if selected && self.zip.selected.insert(index) {
            self.zip.selected_bytes = self
                .zip
                .selected_bytes
                .and_then(|n| n.checked_add(entry.size));
        }
        if !selected && self.zip.selected.remove(&index) {
            self.zip.selected_bytes = self
                .zip
                .selected_bytes
                .and_then(|n| n.checked_sub(entry.size));
        }
    }
    pub fn switch_hash(&mut self, mode: HashMode) {
        if !self.busy() && self.hash.mode != mode {
            std::mem::swap(&mut self.result, &mut self.hash_inactive_result);
            std::mem::swap(&mut self.result_source, &mut self.hash_inactive_source);
            self.hash.mode = mode;
            self.error = None;
        }
    }
    pub fn switch_zip(&mut self, mode: ZipMode) {
        if !self.busy() && self.zip.mode != mode {
            std::mem::swap(&mut self.result, &mut self.zip_inactive_result);
            std::mem::swap(&mut self.result_source, &mut self.zip_inactive_source);
            self.zip.mode = mode;
            self.publication = None;
            self.filter_request = None;
            self.filter_ready = false;
            self.filter_error = None;
            self.error = None;
        }
    }
    fn filter_context(&self, kind: FilterKind) -> Option<(&str, usize)> {
        match (kind, &self.result) {
            (FilterKind::Archive, Some(ResultSet::Archive(rows)))
                if self.zip.mode == ZipMode::Extract =>
            {
                Some((&self.zip.filter, rows.len()))
            }
            (FilterKind::Metadata(mode), Some(ResultSet::Metadata(report)))
                if self.summary == mode =>
            {
                let len = match mode {
                    SummaryMode::Largest => report.summary.largest_files.len(),
                    SummaryMode::Type => report.summary.types.len(),
                    SummaryMode::Folder => report.summary.folders.len(),
                };
                Some((&self.search, len))
            }
            _ => None,
        }
    }
    pub fn filtered_ready(&self, kind: FilterKind) -> bool {
        self.filter_ready
            && self.filter_request.as_ref().is_some_and(|request| {
                Some(request.source) == self.result_source
                    && request.kind == kind
                    && self
                        .filter_context(kind)
                        .is_some_and(|(query, _)| query == request.query)
            })
    }
    /// Called once after rendering. Coalesce on the host; never filter rows in paint.
    pub fn ensure_filter(&mut self, kind: FilterKind) -> Result<Option<FilterRequest>, String> {
        let Some((query, _)) = self.filter_context(kind) else {
            return Ok(None);
        };
        if query.is_empty() {
            self.filter_request = None;
            self.filter_ready = false;
            self.filter_error = None;
            return Ok(None);
        }
        if self.filter_request.as_ref().is_some_and(|r| {
            Some(r.source) == self.result_source && r.kind == kind && r.query == query
        }) {
            return Ok(None);
        }
        let query = query.to_owned();
        let Some(source) = self.result_source else {
            return Ok(None);
        };
        self.filter_generation = self
            .filter_generation
            .checked_add(1)
            .ok_or("Filter generation exhausted; reopen this tool.")?;
        let request = FilterRequest {
            source,
            generation: self.filter_generation,
            kind,
            query,
        };
        self.filter_request = Some(request.clone());
        self.filter_ready = false;
        self.filter_error = None;
        match kind {
            FilterKind::Archive => self.filtered_archive.clear(),
            FilterKind::Metadata(_) => self.filtered_metadata.clear(),
        }
        Ok(Some(request))
    }
    /// Rejects obsolete queries, modes, replaced datasets and malformed indices.
    pub fn accept_filter(&mut self, request: &FilterRequest, indices: Vec<usize>) -> bool {
        if self.filter_request.as_ref() != Some(request)
            || Some(request.source) != self.result_source
        {
            return false;
        }
        let Some((query, count)) = self.filter_context(request.kind) else {
            return false;
        };
        if query != request.query
            || indices.len() > MAX_FILES
            || indices.iter().any(|i| *i >= count)
            || indices.windows(2).any(|w| w[0] >= w[1])
        {
            return false;
        }
        match request.kind {
            FilterKind::Archive => self.filtered_archive = indices,
            FilterKind::Metadata(_) => self.filtered_metadata = indices,
        }
        self.filter_ready = true;
        self.filter_error = None;
        true
    }
    pub fn filter_error_for(&self, kind: FilterKind) -> Option<&str> {
        let request = self.filter_request.as_ref()?;
        if Some(request.source) != self.result_source || request.kind != kind {
            return None;
        }
        let (query, _) = self.filter_context(kind)?;
        (query == request.query)
            .then_some(self.filter_error.as_deref())
            .flatten()
    }
    /// Failed display filtering keeps the valid computed dataset and does not auto-retry.
    pub fn accept_filter_error(&mut self, request: &FilterRequest, mut error: String) -> bool {
        if self.filter_request.as_ref() != Some(request)
            || Some(request.source) != self.result_source
            || self
                .filter_context(request.kind)
                .is_none_or(|(query, _)| query != request.query)
        {
            return false;
        }
        let mut end = error.len().min(4096);
        while !error.is_char_boundary(end) {
            end -= 1;
        }
        error.truncate(end);
        self.filter_error = Some(error);
        self.filter_ready = false;
        true
    }
    pub fn retry_filter(&mut self) -> bool {
        if self.filter_error.take().is_none() {
            return false;
        }
        self.filter_request = None;
        self.filter_ready = false;
        true
    }
    pub fn clear_confirmed(&mut self, what: Confirmation) -> Result<(), String> {
        if self.busy() {
            return Err("Cancel and wait for the current operation before clearing.".into());
        }
        match what {
            Confirmation::HashText => {
                self.hash.text.clear();
                self.hash.secret.clear();
            }
            Confirmation::CloseHex => {
                self.hex_file = None;
                self.hex.query.clear();
            }
            Confirmation::CloseArchive => {
                self.archive_file = None;
                self.zip.selected.clear();
                self.zip.selected_bytes = Some(0);
            }
            Confirmation::SwitchZip(mode) => {
                self.switch_zip(mode);
                return Ok(());
            }
            Confirmation::Clear => {
                self.files.clear();
                self.file_index.clear();
                self.compare_a = None;
                self.compare_b = None;
            }
        }
        self.changed()
    }
    pub fn remove_file(&mut self, id: FileId) -> Result<(), String> {
        if self.busy() {
            return Err("Cancel current work before removing a file.".into());
        }
        self.files.retain(|f| f.id != id);
        self.file_index = self
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| (f.id, i))
            .collect();
        self.changed()
    }
    pub fn accept_selection(
        &mut self,
        target: SelectionTarget,
        values: Vec<SelectedFile>,
        append: bool,
    ) -> Result<(), String> {
        if self.busy() {
            return Err("Keep the existing selection until work has stopped.".into());
        }
        if values.len() > MAX_FILES {
            return Err("Too many selected files.".into());
        }
        let metadata = values
            .iter()
            .try_fold(0usize, |n, f| n.checked_add(f.name.len()))
            .ok_or("Selection metadata overflow")?;
        if metadata > core::MAX_METADATA_BYTES {
            return Err("Selection names exceed the metadata budget.".into());
        }
        if target == SelectionTarget::Batch && append {
            let existing = self
                .files
                .iter()
                .try_fold(0usize, |n, f| n.checked_add(f.name.len()))
                .ok_or("Selection metadata overflow")?;
            if existing
                .checked_add(metadata)
                .is_none_or(|n| n > core::MAX_METADATA_BYTES)
            {
                return Err("Combined selection names exceed the metadata budget.".into());
            }
        }
        let mut ids = if target == SelectionTarget::Batch && append {
            self.files.iter().map(|f| f.id).collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
        if values.iter().any(|f| !ids.insert(f.id)) {
            return Err("Duplicate selected file identity; use the existing row.".into());
        }
        match target {
            SelectionTarget::Batch => {
                if append {
                    if self.files.len().saturating_add(values.len()) > MAX_FILES {
                        return Err("Too many selected files.".into());
                    }
                    self.files.extend(values);
                } else {
                    self.files = values;
                }
            }
            _ => {
                if values.len() != 1 {
                    return Err("Choose exactly one file for this slot.".into());
                }
                let value = values.into_iter().next();
                match target {
                    SelectionTarget::CompareA => self.compare_a = value,
                    SelectionTarget::CompareB => self.compare_b = value,
                    SelectionTarget::Hex => self.hex_file = value,
                    SelectionTarget::Archive => self.archive_file = value,
                    _ => {}
                }
            }
        }
        self.file_index = self
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| (f.id, i))
            .collect();
        self.changed()
    }
}
// Command payloads remain in memory; do not log Debug snapshots of Operation.
pub enum Operation {
    HashFiles {
        files: Vec<FileId>,
    },
    HashText {
        text: String,
        key: Option<SecretKey>,
    },
    Compare {
        a: FileId,
        b: FileId,
    },
    Metadata {
        files: Vec<FileId>,
    },
    HexOpen {
        file: FileId,
        offset: u64,
        length: usize,
    },
    HexSearch {
        file: FileId,
        query: String,
        mode: SearchMode,
        start: u64,
    },
    HexInspect {
        file: FileId,
        offset: u64,
    },
    ArchiveOpen {
        file: FileId,
    },
    CreateZip {
        files: Vec<FileId>,
        name: String,
        level: i64,
    },
    Extract {
        file: FileId,
        members: Vec<usize>,
        output: ExtractionOutput,
        budget: u64,
    },
}
pub enum Export {
    Checksums,
    CompareReport,
    MetadataReport,
    HexDump {
        file: FileId,
        start: u64,
        end: u64,
        width: usize,
    },
}
pub enum Intent {
    Pick {
        target: SelectionTarget,
        folder: bool,
        append: bool,
    },
    PasteFiles {
        target: SelectionTarget,
    },
    Start {
        ticket: Ticket,
        operation: Operation,
    },
    Cancel(Ticket),
    Remove(FileId),
    Clear(Confirmation),
    Copy(String),
    Save(Export),
    FilterArchive(FilterRequest),
    FilterMetadata(FilterRequest),
}
