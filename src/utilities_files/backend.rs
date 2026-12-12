//! Authorized retained-file backend; no native panels, clipboard or JSON paths.
#![forbid(unsafe_code)]
use super::file_io;
use super::file_io::{
    Entry, ExplicitSelection, FileCursor, Limits, OutputAuthorization, PublicationGate,
    SelectedFile, SelectedRoot, StageFile, StageTree,
};
use super::model;
use super::worker::Context;
use model::{Export, FileId, Operation, ResultSet, Ticket};
use polymath_file_tools as core;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
const DIRECT_LIMIT: usize = 64;
fn message(error: impl std::fmt::Display) -> String {
    error.to_string()
}
fn fail(text: &str) -> io::Error {
    io::Error::other(text)
}
fn next_id() -> Result<FileId, String> {
    NEXT_ID
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
        .map(FileId)
        .map_err(|_| "File selection identifiers exhausted.".into())
}
fn label(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.len() > 4096
        || name.contains(['/', '\\', '\0'])
        || name == "."
        || name == ".."
    {
        return Err("Selection needs one nonempty display basename.".into());
    }
    Ok(())
}
fn joined(root: &str, components: &[OsString]) -> Result<String, String> {
    let mut path = root.to_owned();
    for component in components {
        let component = component
            .to_str()
            .ok_or("This export requires a valid UTF-8 filename; the original is unchanged.")?;
        path.push('/');
        path.push_str(component);
        if path.len() > 4096 {
            return Err("Selected relative path exceeds 4 KiB.".into());
        }
    }
    Ok(path)
}

enum Source {
    File(Arc<SelectedFile>),
    Child {
        root: Arc<SelectedRoot>,
        entry: Entry,
    },
    Directory {
        root: Arc<SelectedRoot>,
        entry: Option<Entry>,
    },
}
struct Stored {
    row: model::SelectedFile,
    source: Source,
    skipped: usize,
}
struct Cached {
    ticket: Ticket,
    result: ResultSet,
    sources: Vec<FileId>,
}
pub struct Backend {
    instance: u64,
    files: BTreeMap<FileId, Stored>,
    roots: Vec<Arc<SelectedRoot>>,
    direct: usize,
    accounted: usize,
    cached: BTreeMap<u8, Cached>,
}
impl Backend {
    pub fn new(instance: u64) -> Self {
        Self {
            instance,
            files: BTreeMap::new(),
            roots: Vec::new(),
            direct: 0,
            accounted: 0,
            cached: BTreeMap::new(),
        }
    }
    fn context(&self, context: &Context) -> Result<(), String> {
        if context.ticket().instance != self.instance {
            return Err("Selection belongs to a different workspace session.".into());
        }
        context.check().map_err(message)
    }
    pub fn authority_handle_count(&self) -> usize {
        self.direct * 2 + self.roots.len()
    }
    pub fn authority_metadata_bytes(&self) -> usize {
        self.accounted
    }
    pub fn selected_count(&self) -> usize {
        self.files.len()
    }
    pub fn selected(&self, id: FileId) -> Option<&model::SelectedFile> {
        self.files.get(&id).map(|s| &s.row)
    }
    fn get(&self, id: FileId) -> Result<&Stored, String> {
        self.files.get(&id).ok_or_else(|| {
            "File selection is missing or belongs to another session; select it again.".into()
        })
    }
    fn cost(row: &model::SelectedFile) -> Result<usize, String> {
        row.name
            .len()
            .checked_mul(4)
            .and_then(|n| n.checked_add(512))
            .ok_or_else(|| "Selection metadata overflow.".into())
    }
    fn stored_cost(value: &Stored) -> Result<usize, String> {
        let mut cost = Self::cost(&value.row)?;
        let entry = match &value.source {
            Source::Child { entry, .. } => Some(entry),
            Source::Directory { entry, .. } => entry.as_ref(),
            Source::File(_) => None,
        };
        if let Some(entry) = entry {
            use std::os::unix::ffi::OsStrExt;
            for component in &entry.components {
                cost = cost
                    .checked_add(component.as_bytes().len())
                    .and_then(|n| n.checked_add(32))
                    .ok_or("Selection metadata overflow.")?;
            }
        }
        Ok(cost)
    }
    fn admit(&mut self, values: Vec<Stored>) -> Result<Vec<model::SelectedFile>, String> {
        let count = self
            .files
            .len()
            .checked_add(values.len())
            .ok_or("Selection count overflow.")?;
        let cost = values.iter().try_fold(self.accounted, |n, value| {
            n.checked_add(Self::stored_cost(value)?)
                .ok_or_else(|| "Selection metadata overflow.".to_string())
        })?;
        if count > core::MAX_ENTRIES || cost > core::MAX_METADATA_BYTES {
            return Err("Selection exceeds 100,000 rows or 32 MiB accounted metadata.".into());
        }
        let rows = values.iter().map(|s| s.row.clone()).collect();
        for value in values {
            self.files.insert(value.row.id, value);
        }
        self.accounted = cost;
        // Adding authority does not change any cached source. Failed multi-picks
        // can safely prune the newly admitted IDs without losing old snapshots.
        Ok(rows)
    }
    pub fn accept_file(
        &mut self,
        token: ExplicitSelection,
        basename: String,
        context: &mut Context,
    ) -> Result<model::SelectedFile, String> {
        self.context(context)?;
        label(&basename)?;
        if self.direct + self.roots.len() >= DIRECT_LIMIT {
            return Err("At most 64 direct files/folder anchors may be retained per workspace. Remove a selection first.".into());
        }
        let file = Arc::new(token.open_file().map_err(message)?);
        let row = model::SelectedFile {
            id: next_id()?,
            name: basename,
            logical_bytes: file.initial_stamp().length,
            directory: false,
            issue: None,
        };
        self.context(context)?;
        self.admit(vec![Stored {
            row: row.clone(),
            source: Source::File(file),
            skipped: 0,
        }])?;
        self.direct += 1;
        Ok(row)
    }
    pub fn accept_folder(
        &mut self,
        token: ExplicitSelection,
        basename: String,
        context: &mut Context,
    ) -> Result<Vec<model::SelectedFile>, String> {
        self.context(context)?;
        label(&basename)?;
        if self.direct + self.roots.len() >= DIRECT_LIMIT {
            return Err(
                "At most 64 direct files/folder anchors may be retained per workspace.".into(),
            );
        }
        let root = Arc::new(token.open_directory().map_err(message)?);
        let report = root
            .scan(Limits::default(), context.gate())
            .map_err(message)?;
        let skipped = report.skipped.len();
        let issue = (skipped > 0).then(|| format!("Partial folder scan: {skipped} unavailable, linked or special entries were skipped."));
        let mut values = vec![Stored {
            row: model::SelectedFile {
                id: next_id()?,
                name: basename.clone(),
                logical_bytes: 0,
                directory: true,
                issue,
            },
            source: Source::Directory {
                root: Arc::clone(&root),
                entry: None,
            },
            skipped,
        }];
        let mut cost = self
            .accounted
            .checked_add(Self::stored_cost(&values[0])?)
            .ok_or("Selection metadata overflow.")?;
        for entry in report.entries {
            self.context(context)?;
            let directory = entry.stamp.kind == rust_directory_kind();
            let row = model::SelectedFile {
                id: next_id()?,
                name: joined(&basename, &entry.components)?,
                logical_bytes: if directory { 0 } else { entry.stamp.length },
                directory,
                issue: None,
            };
            let source = if directory {
                Source::Directory {
                    root: Arc::clone(&root),
                    entry: Some(entry),
                }
            } else {
                Source::Child {
                    root: Arc::clone(&root),
                    entry,
                }
            };
            let value = Stored {
                row,
                source,
                skipped: 0,
            };
            cost = cost
                .checked_add(Self::stored_cost(&value)?)
                .ok_or("Selection metadata overflow.")?;
            if cost > core::MAX_METADATA_BYTES
                || self.files.len() + values.len() >= core::MAX_ENTRIES
            {
                return Err("Folder selection exceeds the bounded manifest budget.".into());
            }
            values.push(value);
        }
        root.validate().map_err(message)?;
        self.context(context)?;
        let rows = self.admit(values)?;
        self.roots.push(root);
        Ok(rows)
    }
    pub fn remove(&mut self, id: FileId, context: &Context) -> Result<(), String> {
        self.context(context)?;
        if let Some(value) = self.files.remove(&id) {
            self.accounted = self.accounted.saturating_sub(Self::stored_cost(&value)?);
            if matches!(value.source, Source::File(_)) {
                self.direct = self.direct.saturating_sub(1);
            }
        }
        self.roots.retain(|root| Arc::strong_count(root) > 1);
        self.cached.clear();
        Ok(())
    }
    pub fn clear(&mut self, context: &Context) -> Result<(), String> {
        self.context(context)?;
        self.files.clear();
        self.roots.clear();
        self.direct = 0;
        self.accounted = 0;
        self.cached.clear();
        Ok(())
    }
    pub fn retain_only(
        &mut self,
        keep: &BTreeSet<FileId>,
        context: &Context,
    ) -> Result<(), String> {
        self.context(context)?;
        for id in keep {
            self.get(*id)?;
        }
        self.prune_authority(keep);
        Ok(())
    }
    /// Trusted family cleanup only: can release cancelled/stale admissions even
    /// after their job gate stopped. No pathname lookup, opening, or publication.
    pub fn prune_authority(&mut self, keep: &BTreeSet<FileId>) {
        self.files.retain(|id, _| keep.contains(id));
        self.direct = self
            .files
            .values()
            .filter(|s| matches!(s.source, Source::File(_)))
            .count();
        self.accounted = self.files.values().fold(0usize, |n, s| {
            n.saturating_add(Self::stored_cost(s).unwrap_or(core::MAX_METADATA_BYTES))
        });
        self.roots.retain(|root| Arc::strong_count(root) > 1);
        self.cached
            .retain(|_, cached| cached.sources.iter().all(|id| self.files.contains_key(id)));
    }
    /// Called only for a native Save result, never with an ordinary JSON path.
    pub fn authorize_native_destination(
        &self,
        path: PathBuf,
    ) -> Result<OutputAuthorization, String> {
        let roots: Vec<_> = self.roots.iter().map(Arc::as_ref).collect();
        OutputAuthorization::from_native_save(path, &roots).map_err(message)
    }
    fn opened(&self, id: FileId) -> Result<Arc<SelectedFile>, String> {
        match &self.get(id)?.source {
            Source::File(file) => {
                file.validate().map_err(message)?;
                Ok(Arc::clone(file))
            }
            Source::Child { root, entry } => {
                root.validate().map_err(message)?;
                Ok(Arc::new(root.reopen(entry).map_err(message)?))
            }
            Source::Directory { .. } => Err("Choose a regular file for this operation.".into()),
        }
    }
    fn validate(&self, ids: &[FileId]) -> Result<(), String> {
        for id in ids {
            match &self.get(*id)?.source {
                Source::Directory { root, entry } => {
                    root.validate().map_err(message)?;
                    if let Some(entry) = entry {
                        root.validate_entry(entry).map_err(message)?;
                    }
                }
                _ => self.opened(*id)?.validate().map_err(message)?,
            }
        }
        Ok(())
    }
    fn list(&self, ids: &[FileId]) -> Result<(), String> {
        if ids.len() > core::MAX_ENTRIES {
            return Err("Too many selected files.".into());
        }
        let mut seen = BTreeSet::new();
        for id in ids {
            self.get(*id)?;
            if !seen.insert(*id) {
                return Err("Duplicate file selection.".into());
            }
        }
        Ok(())
    }
    pub fn run(
        &mut self,
        operation: Operation,
        destination: Option<OutputAuthorization>,
        context: &mut Context,
    ) -> Result<ResultSet, String> {
        self.context(context)?;
        let cache_key = operation_cache_key(&operation);
        if let Some(key) = cache_key.filter(|key| *key != 0) {
            self.cached.remove(&key);
        }
        let mut ids = operation_sources(&operation);
        let mut result = match operation {
            Operation::HashFiles { files } => self.hash_files(&files, context)?,
            Operation::HashText { text, key } => {
                if text.len() > model::MAX_TEXT
                    || key.as_ref().is_some_and(|k| k.len() > model::MAX_TEXT)
                {
                    return Err("Text or HMAC key exceeds 1 MiB.".into());
                }
                let mut control = ProgressControl::new(context, "Hashing text", None);
                let value = core::streams::hash_reader(
                    &mut io::Cursor::new(text.as_bytes()),
                    text.len() as u64,
                    key.as_ref().map(|k| k.as_bytes()),
                    &mut control,
                )
                .map_err(message)?;
                control.finish()?;
                ResultSet::TextHash(value)
            }
            Operation::Compare { a, b } => {
                let a = self.opened(a)?;
                let b = self.opened(b)?;
                let mut left = reader(Arc::clone(&a), context.gate());
                let mut right = reader(Arc::clone(&b), context.gate());
                let mut control = ProgressControl::new(context, "Comparing bytes", None);
                let value = core::streams::compare_readers(
                    &mut left,
                    a.initial_stamp().length,
                    &mut right,
                    b.initial_stamp().length,
                    &mut control,
                )
                .map_err(message)?;
                control.finish()?;
                a.validate().map_err(message)?;
                b.validate().map_err(message)?;
                ResultSet::Compare(value)
            }
            Operation::Metadata { files } => self.metadata(&files, context)?,
            Operation::HexOpen {
                file,
                offset,
                length,
            } => self.hex(file, offset, length, None, false, context)?,
            Operation::HexInspect { file, offset } => {
                self.hex(file, offset, 256, None, true, context)?
            }
            Operation::HexSearch {
                file,
                query,
                mode,
                start,
            } => {
                let pattern = core::hex::parse_search(
                    &query,
                    match mode {
                        model::SearchMode::Auto => "Auto",
                        model::SearchMode::Hex => "Hex",
                        model::SearchMode::Text => "Text",
                    },
                )
                .map_err(message)?;
                self.hex(file, start, 4096, Some(pattern), false, context)?
            }
            Operation::ArchiveOpen { file } => {
                let selected = self.opened(file)?;
                let input = reader(Arc::clone(&selected), context.gate());
                let mut control = ProgressControl::new(context, "Reading archive", Some(file));
                let archive = core::archive::Archive::open(input, &mut control).map_err(message)?;
                control.finish()?;
                selected.validate().map_err(message)?;
                ResultSet::Archive(archive.entries().to_vec())
            }
            Operation::CreateZip { files, name, level } => {
                label(&name)?;
                self.create_zip(
                    &files,
                    level,
                    destination.ok_or("Choose a new ZIP destination.")?,
                    context,
                )?
            }
            Operation::Extract {
                file,
                members,
                output,
                budget,
            } => self.extract(
                file,
                &members,
                output,
                budget,
                destination.ok_or("Choose a new extraction destination.")?,
                context,
            )?,
        };
        if let ResultSet::Hashes(rows) = &mut result {
            if let Some(previous) = self.cached.remove(&0) {
                if previous.ticket.instance == context.ticket().instance
                    && previous.ticket.revision == context.ticket().revision
                {
                    if let ResultSet::Hashes(mut old) = previous.result {
                        let mut positions: BTreeMap<_, _> = old
                            .iter()
                            .enumerate()
                            .map(|(i, row)| (row.file, i))
                            .collect();
                        for row in std::mem::take(rows) {
                            if let Some(&index) = positions.get(&row.file) {
                                old[index] = row;
                            } else {
                                positions.insert(row.file, old.len());
                                old.push(row);
                            }
                        }
                        if old
                            .len()
                            .checked_mul(2048)
                            .is_none_or(|n| n > core::MAX_METADATA_BYTES)
                        {
                            return Err("Merged hash results exceed 32 MiB.".into());
                        }
                        for row in &mut old {
                            if row.result.is_ok() {
                                if let Err(error) = self.validate(&[row.file]) {
                                    row.result = Err(error);
                                }
                            }
                        }
                        *rows = old;
                        ids = previous
                            .sources
                            .into_iter()
                            .chain(ids)
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .collect();
                    }
                }
            }
        }
        if !matches!(result, ResultSet::Published(_)) {
            self.context(context)?;
            if let Some(key) = cache_key {
                self.cached.insert(
                    key,
                    Cached {
                        ticket: context.ticket(),
                        result: result.clone(),
                        sources: ids,
                    },
                );
            }
        }
        Ok(result)
    }
    /// Validate an exact visible snapshot before a trusted host copies its data.
    pub fn validate_snapshot(
        &self,
        source: Option<Ticket>,
        context: &Context,
    ) -> Result<(), String> {
        self.context(context)?;
        let source =
            source.ok_or("No current result is available; run the tool before copying.")?;
        if source.instance != context.ticket().instance {
            return Err("Result is stale; run the tool again before copying.".into());
        }
        let cached = self
            .cached
            .values()
            .find(|entry| entry.ticket == source)
            .ok_or("Result is stale; run the tool again before copying.")?;
        if let ResultSet::Hashes(rows) = &cached.result {
            let successful: Vec<_> = rows
                .iter()
                .filter(|row| row.result.is_ok())
                .map(|row| row.file)
                .collect();
            self.validate(&successful)
        } else {
            self.validate(&cached.sources)
        }
    }
    pub fn filter(
        &self,
        request: model::FilterRequest,
        context: &mut Context,
    ) -> Result<Vec<usize>, String> {
        self.context(context)?;
        if request.query.len() > 4096 {
            return Err("Filter text exceeds 4 KiB.".into());
        }
        let key = match request.kind {
            model::FilterKind::Archive => 5,
            model::FilterKind::Metadata(_) => 3,
        };
        let cached = self
            .cached
            .get(&key)
            .ok_or("Run the tool before filtering.")?;
        if cached.ticket != request.source {
            return Err("Filter source is stale; request it for the current result.".into());
        }
        let query = request.query.to_lowercase();
        let mut indices = Vec::new();
        match (&request.kind, &cached.result) {
            (model::FilterKind::Archive, ResultSet::Archive(rows)) => {
                for (index, row) in rows.iter().enumerate() {
                    self.context(context)?;
                    if row.path.to_lowercase().contains(&query) {
                        indices.push(index);
                    }
                }
            }
            (model::FilterKind::Metadata(mode), ResultSet::Metadata(report)) => {
                let names: Box<dyn Iterator<Item = &str> + '_> = match mode {
                    model::SummaryMode::Largest => {
                        Box::new(report.summary.largest_files.iter().map(|r| r.path.as_str()))
                    }
                    model::SummaryMode::Type => {
                        Box::new(report.summary.types.iter().map(|r| r.name.as_str()))
                    }
                    model::SummaryMode::Folder => {
                        Box::new(report.summary.folders.iter().map(|r| r.name.as_str()))
                    }
                };
                for (index, name) in names.enumerate() {
                    self.context(context)?;
                    if name.to_lowercase().contains(&query) {
                        indices.push(index);
                    }
                }
            }
            _ => return Err("Filter mode does not match the result.".into()),
        }
        Ok(indices)
    }
}

// Use the kind supplied by the IO module without adding a second rustix version.
fn rust_directory_kind() -> rustix::fs::FileType {
    rustix::fs::FileType::Directory
}

struct ProgressControl<'a> {
    context: &'a mut Context,
    phase: &'static str,
    file: Option<FileId>,
    fault: Option<String>,
}
impl<'a> ProgressControl<'a> {
    fn new(context: &'a mut Context, phase: &'static str, file: Option<FileId>) -> Self {
        Self {
            context,
            phase,
            file,
            fault: None,
        }
    }
    fn finish(&mut self) -> Result<(), String> {
        if let Some(error) = self.fault.take() {
            return Err(error);
        }
        self.context.check().map_err(message)
    }
}
impl core::Control for ProgressControl<'_> {
    fn check(&mut self) -> core::Result<()> {
        self.finish().map_err(|e| core::error("host", e))
    }
    fn progress(&mut self, processed: u64, total: Option<u64>) {
        if let Err(error) = self.context.progress(model::Progress {
            phase: self.phase.into(),
            file: self.file,
            processed,
            total,
            completed_files: 0,
            discovered: 0,
            cancelling: false,
        }) {
            self.fault = Some(message(error));
        }
    }
}
struct OwnedCursor {
    selected: Arc<SelectedFile>,
    position: u64,
}
impl Read for OwnedCursor {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let (count, position) = self.selected.with_validated_ref(|file, _| {
            let mut cursor = FileCursor::new(file);
            cursor.seek(SeekFrom::Start(self.position))?;
            let count = cursor.read(bytes)?;
            Ok((count, cursor.position()))
        })?;
        self.position = position;
        Ok(count)
    }
}
impl Seek for OwnedCursor {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let position = self.selected.with_validated_ref(|file, _| {
            let mut cursor = FileCursor::new(file);
            cursor.seek(SeekFrom::Start(self.position))?;
            cursor.seek(from)
        })?;
        self.position = position;
        Ok(position)
    }
}
type Reader = core::CancelReader<OwnedCursor>;
fn reader(selected: Arc<SelectedFile>, gate: &PublicationGate) -> Reader {
    let gate = gate.clone();
    core::CancelReader::with_cancel(
        OwnedCursor {
            selected,
            position: 0,
        },
        move || gate.is_cancelled(),
    )
}
fn operation_sources(operation: &Operation) -> Vec<FileId> {
    match operation {
        Operation::HashFiles { files }
        | Operation::Metadata { files }
        | Operation::CreateZip { files, .. } => files.clone(),
        Operation::Compare { a, b } => vec![*a, *b],
        Operation::HexOpen { file, .. }
        | Operation::HexSearch { file, .. }
        | Operation::HexInspect { file, .. }
        | Operation::ArchiveOpen { file }
        | Operation::Extract { file, .. } => vec![*file],
        Operation::HashText { .. } => Vec::new(),
    }
}
fn operation_cache_key(operation: &Operation) -> Option<u8> {
    match operation {
        Operation::HashFiles { .. } => Some(0),
        Operation::HashText { .. } => Some(1),
        Operation::Compare { .. } => Some(2),
        Operation::Metadata { .. } => Some(3),
        Operation::HexOpen { .. } | Operation::HexSearch { .. } | Operation::HexInspect { .. } => {
            Some(4)
        }
        Operation::ArchiveOpen { .. } => Some(5),
        Operation::CreateZip { .. } | Operation::Extract { .. } => None,
    }
}

impl Backend {
    fn hash_files(&self, ids: &[FileId], context: &mut Context) -> Result<ResultSet, String> {
        self.list(ids)?;
        if ids
            .len()
            .checked_mul(2048)
            .is_none_or(|n| n > core::MAX_METADATA_BYTES)
        {
            return Err(
                "Hash results exceed the 32 MiB result budget; choose a smaller batch.".into(),
            );
        }
        let mut records = Vec::new();
        for id in ids {
            self.context(context)?;
            let value = self.get(*id)?;
            if value.row.directory {
                if let Some(error) = &value.row.issue {
                    records.push(model::HashRecord {
                        file: *id,
                        result: Err(error.clone()),
                    });
                }
                continue;
            }
            let result = (|| {
                let selected = self.opened(*id)?;
                let mut input = reader(Arc::clone(&selected), context.gate());
                let mut control = ProgressControl::new(context, "Hashing files", Some(*id));
                let hash = core::streams::hash_reader(
                    &mut input,
                    selected.initial_stamp().length,
                    None,
                    &mut control,
                )
                .map_err(message)?;
                control.finish()?;
                selected.validate().map_err(message)?;
                Ok(hash)
            })();
            self.context(context)?;
            records.push(model::HashRecord { file: *id, result });
        }
        // An earlier file may have changed while a later file was being read.
        for record in &mut records {
            if record.result.is_ok() {
                if let Err(error) = self.validate(&[record.file]) {
                    record.result = Err(error);
                }
            }
        }
        Ok(ResultSet::Hashes(records))
    }
    fn metadata(&self, ids: &[FileId], context: &mut Context) -> Result<ResultSet, String> {
        self.list(ids)?;
        self.validate(ids)?;
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        let mut skipped = 0usize;
        let mut directories = BTreeSet::new();
        let mut nonempty = BTreeSet::new();
        for id in ids {
            self.context(context)?;
            let value = self.get(*id)?;
            if value.row.directory {
                directories.insert(value.row.name.clone());
            } else {
                entries.push(core::metadata::Entry {
                    path: value.row.name.clone(),
                    size: value.row.logical_bytes,
                    mime: String::new(),
                });
            }
            let mut prefix = value.row.name.as_str();
            while let Some((parent, _)) = prefix.rsplit_once('/') {
                nonempty.insert(parent.to_owned());
                prefix = parent;
            }
            skipped = skipped
                .checked_add(value.skipped)
                .ok_or("Skipped count overflow.")?;
            if let Some(error) = &value.row.issue {
                errors.push(error.clone());
            }
        }
        let empty_directories = directories.difference(&nonempty).count();
        let mut control = ProgressControl::new(context, "Summarizing metadata", None);
        let summary = core::metadata::summarize(entries, &mut control).map_err(message)?;
        control.finish()?;
        self.validate(ids)?;
        Ok(ResultSet::Metadata(model::MetadataResult {
            summary,
            empty_directories,
            skipped,
            errors,
        }))
    }
    fn hex(
        &self,
        id: FileId,
        offset: u64,
        length: usize,
        pattern: Option<Vec<u8>>,
        inspect: bool,
        context: &mut Context,
    ) -> Result<ResultSet, String> {
        let selected = self.opened(id)?;
        let size = selected.initial_stamp().length;
        let mut input = reader(Arc::clone(&selected), context.gate());
        let mut control = ProgressControl::new(context, "Reading hex", Some(id));
        let search = pattern
            .as_ref()
            .map(|pattern| core::hex::search(&mut input, size, pattern, offset, 1000, &mut control))
            .transpose()
            .map_err(message)?;
        let at = search
            .as_ref()
            .and_then(|s| s.offsets.first().copied())
            .unwrap_or(offset);
        let window =
            core::hex::window(&mut input, size, at, length, &mut control).map_err(message)?;
        let inspector = if inspect {
            inspector_fields(core::hex::inspect(&window.bytes).map_err(message)?)
        } else {
            Vec::new()
        };
        control.finish()?;
        selected.validate().map_err(message)?;
        Ok(ResultSet::Hex(model::HexResult {
            window,
            search,
            inspector,
            selected: inspect.then_some(offset),
        }))
    }
    fn create_zip(
        &self,
        ids: &[FileId],
        level: i64,
        destination: OutputAuthorization,
        context: &mut Context,
    ) -> Result<ResultSet, String> {
        self.list(ids)?;
        self.validate(ids)?;
        let level = u8::try_from(level).map_err(|_| "Invalid ZIP compression level.")?;
        let entries: Vec<_> = ids
            .iter()
            .map(|id| {
                let value = self.get(*id)?;
                if value.row.issue.is_some() {
                    return Err(
                        "Resolve the partial folder selection before creating its archive."
                            .to_string(),
                    );
                }
                Ok(core::archive::Member {
                    path: value.row.name.clone(),
                    size: value.row.logical_bytes,
                    directory: value.row.directory,
                })
            })
            .collect::<Result<_, String>>()?;
        core::archive::validate_manifest(&entries).map_err(message)?;
        let gate = context.gate().clone();
        let mut stage = StageFile::create(destination, &gate).map_err(message)?;
        let written = (|| {
            let mut sources = Sources {
                backend: self,
                ids,
                gate: gate.clone(),
            };
            let mut control = ProgressControl::new(context, "Creating archive", None);
            core::archive::create(stage.writer(), &entries, &mut sources, level, &mut control)
                .map_err(message)?;
            control.finish()?;
            self.validate(ids)?;
            stage.writer().metadata().map(|m| m.len()).map_err(message)
        })();
        let bytes = match written {
            Ok(bytes) => bytes,
            Err(error) => return Err(abort_file(stage, error)),
        };
        let receipt = stage
            .publish(&gate, || self.validate(ids).map_err(fail_owned))
            .map_err(message)?;
        Ok(publication(
            receipt,
            bytes,
            entries.iter().filter(|e| !e.directory).count(),
            0,
            0,
        ))
    }
    fn extract(
        &self,
        id: FileId,
        members: &[usize],
        output: model::ExtractionOutput,
        budget: u64,
        destination: OutputAuthorization,
        context: &mut Context,
    ) -> Result<ResultSet, String> {
        let selected = self.opened(id)?;
        let input = reader(Arc::clone(&selected), context.gate());
        let gate = context.gate().clone();
        let mut control = ProgressControl::new(context, "Opening selected archive", Some(id));
        let mut archive = core::archive::Archive::open(input, &mut control).map_err(message)?;
        let selection = archive
            .prepare_selection(members, budget)
            .map_err(message)?;
        control.finish()?;
        let chosen: Vec<_> = selection
            .indices()
            .iter()
            .map(|i| archive.entries()[*i].clone())
            .collect();
        let total = chosen.iter().try_fold(0u64, |n, e| {
            n.checked_add(e.size).ok_or("Expanded size overflow.")
        })?;
        let count = chosen.iter().filter(|e| !e.directory).count();
        selected.validate().map_err(message)?;
        match output {
            model::ExtractionOutput::Zip => {
                let mut stage = StageFile::create(destination, &gate).map_err(message)?;
                let result = (|| {
                    let mut control =
                        ProgressControl::new(context, "Repacking selected entries", Some(id));
                    archive
                        .as_zip(&selection, stage.writer(), 6, &mut control)
                        .map_err(message)?;
                    control.finish()?;
                    selected.validate().map_err(message)?;
                    stage.writer().metadata().map(|m| m.len()).map_err(message)
                })();
                let bytes = match result {
                    Ok(value) => value,
                    Err(error) => return Err(abort_file(stage, error)),
                };
                let receipt = stage
                    .publish(&gate, || selected.validate())
                    .map_err(message)?;
                Ok(publication(receipt, bytes, count, 0, 0))
            }
            model::ExtractionOutput::Folder => {
                let mut stage = StageTree::create(destination, &gate).map_err(message)?;
                let result = (|| {
                    let mut dirs = BTreeSet::<Vec<OsString>>::new();
                    let mut paths = BTreeMap::new();
                    for entry in &chosen {
                        let components: Vec<OsString> = entry
                            .path
                            .trim_end_matches('/')
                            .split('/')
                            .map(OsString::from)
                            .collect();
                        for end in 1..components.len() {
                            dirs.insert(components[..end].to_vec());
                        }
                        if entry.directory {
                            dirs.insert(components.clone());
                        }
                        paths.insert(entry.index, components);
                    }
                    let mut dirs: Vec<_> = dirs.into_iter().collect();
                    dirs.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
                    for directory in &dirs {
                        stage.reserve_directory(directory, &gate).map_err(message)?;
                    }
                    let mut reserved = Vec::new();
                    for entry in &chosen {
                        if !entry.directory {
                            reserved.push((
                                entry.index,
                                stage
                                    .reserve_file(&paths[&entry.index], &gate)
                                    .map_err(message)?,
                            ));
                        }
                    }
                    stage.seal_manifest(&gate).map_err(message)?;
                    for (index, member) in reserved {
                        let mut control =
                            ProgressControl::new(context, "Extracting selected entries", Some(id));
                        stage
                            .write_member(member, &gate, |file| {
                                archive
                                    .extract_file(&selection, index, file, &mut control)
                                    .map_err(io::Error::other)
                            })
                            .map_err(message)?;
                        control.finish()?;
                    }
                    selected.validate().map_err(message)?;
                    Ok::<(), String>(())
                })();
                if let Err(error) = result {
                    return Err(abort_tree(stage, error));
                }
                let receipt = stage
                    .publish(&gate, || selected.validate())
                    .map_err(message)?;
                Ok(publication(receipt, total, count, 0, 0))
            }
        }
    }
    pub fn export(
        &self,
        export: Export,
        destination: OutputAuthorization,
        context: &mut Context,
    ) -> Result<ResultSet, String> {
        self.context(context)?;
        let key = match &export {
            Export::Checksums => Some(0),
            Export::CompareReport => Some(2),
            Export::MetadataReport => Some(3),
            Export::HexDump { .. } => None,
        };
        let source = key
            .and_then(|key| self.cached.get(&key))
            .map(|cached| cached.ticket);
        if key.is_some()
            && source.is_none_or(|source| {
                source.instance != context.ticket().instance
                    || source.revision != context.ticket().revision
            })
        {
            return Err("Result is stale; run the tool again before export.".into());
        }
        self.export_snapshot(export, source, destination, context)
    }
    /// Export the exact retained dataset, independently of later mode edits.
    pub fn export_snapshot(
        &self,
        export: Export,
        source: Option<Ticket>,
        destination: OutputAuthorization,
        context: &mut Context,
    ) -> Result<ResultSet, String> {
        self.context(context)?;
        if let Export::HexDump {
            file,
            start,
            end,
            width,
        } = export
        {
            let selected = self.opened(file)?;
            let length = end
                .checked_sub(start)
                .ok_or("Hex export end is before start.")?;
            core::hex::dump_upper_bound(length, width).map_err(message)?;
            let gate = context.gate().clone();
            let mut stage = StageFile::create(destination, &gate).map_err(message)?;
            let result = (|| {
                let mut input = reader(Arc::clone(&selected), &gate);
                let mut control = ProgressControl::new(context, "Exporting hex dump", Some(file));
                let bytes = core::hex::write_dump(
                    &mut input,
                    stage.writer(),
                    selected.initial_stamp().length,
                    start,
                    length,
                    width,
                    &mut control,
                )
                .map_err(message)?;
                control.finish()?;
                selected.validate().map_err(message)?;
                Ok::<u64, String>(bytes)
            })();
            let bytes = match result {
                Ok(value) => value,
                Err(error) => return Err(abort_file(stage, error)),
            };
            let receipt = stage
                .publish(&gate, || selected.validate())
                .map_err(message)?;
            return Ok(publication(receipt, bytes, 1, 0, 0));
        }
        let cache_key = match export {
            Export::Checksums => 0,
            Export::CompareReport => 2,
            Export::MetadataReport => 3,
            Export::HexDump { .. } => return Err("Unexpected hex export dispatch.".into()),
        };
        let cached = self
            .cached
            .get(&cache_key)
            .ok_or("Run this tool before exporting its result.")?;
        if source != Some(cached.ticket) || cached.ticket.instance != context.ticket().instance {
            return Err("Result is stale; run the tool again before export.".into());
        }
        let mut sources = cached.sources.clone();
        let mut complete = 1;
        let mut failed = 0;
        let text = match (&export, &cached.result) {
            (Export::Checksums, ResultSet::Hashes(rows)) => {
                let mut output = String::new();
                sources.clear();
                complete = 0;
                for row in rows {
                    let Ok(hash) = &row.result else { failed += 1; continue; };
                    let sha = hash.digests.get("sha256").ok_or("Missing SHA-256 digest.")?;
                    sources.push(row.file);
                    complete += 1;
                    let name = &self.get(row.file)?.row.name;
                    let line = core::streams::checksum_record(name, &sha.hex).map_err(message)?;
                    bounded_push(&mut output, &line)?;
                }
                if complete == 0 { return Err("No completed checksum rows to export.".into()); }
                output
            },
            (Export::CompareReport, ResultSet::Compare(value)) => serde_json::to_string_pretty(value).map_err(message)? + "\n",
            (Export::MetadataReport, ResultSet::Metadata(value)) => {
                serde_json::to_string_pretty(&serde_json::json!({"summary":value.summary,"emptyDirectories":value.empty_directories,"skipped":value.skipped,"errors":value.errors})).map_err(message)? + "\n"
            },
            _ => return Err("This export does not match the current result.".into()),
        };
        self.validate(&sources)?;
        if text.len() > core::MAX_METADATA_BYTES {
            return Err("Report export exceeds the 32 MiB output budget.".into());
        }
        let gate = context.gate().clone();
        let mut stage = StageFile::create(destination, &gate).map_err(message)?;
        for chunk in text.as_bytes().chunks(core::BUFFER_BYTES) {
            if let Err(error) = gate.check().and_then(|_| stage.writer().write_all(chunk)) {
                return Err(abort_file(stage, message(error)));
            }
        }
        let receipt = stage
            .publish(&gate, || self.validate(&sources).map_err(fail_owned))
            .map_err(message)?;
        Ok(publication(receipt, text.len() as u64, complete, failed, 0))
    }
}
fn fail_owned(text: String) -> io::Error {
    fail(&text)
}
fn bounded_push(output: &mut String, piece: &str) -> Result<(), String> {
    if output
        .len()
        .checked_add(piece.len())
        .is_none_or(|n| n > core::MAX_METADATA_BYTES)
    {
        return Err("Export report exceeds 32 MiB.".into());
    }
    output.push_str(piece);
    Ok(())
}
fn abort_file(stage: StageFile, error: String) -> String {
    match stage.abort() {
        Ok(()) => error,
        Err(cleanup) => format!("{error} An owned stage could not be removed: {cleanup}"),
    }
}
fn abort_tree(stage: StageTree, error: String) -> String {
    match stage.abort() {
        Ok(()) => error,
        Err(cleanup) => {
            format!("{error} An owned staging folder could not be fully removed: {cleanup}")
        }
    }
}
fn publication(
    receipt: file_io::Published,
    bytes: u64,
    complete: usize,
    failed: usize,
    skipped: usize,
) -> ResultSet {
    ResultSet::Published(model::Publication {
        destination: receipt.name.to_string_lossy().into_owned(),
        warning: receipt.durability_warning.then(|| {
            "The complete output was saved, but directory durability could not be confirmed.".into()
        }),
        bytes,
        complete,
        failed,
        skipped,
    })
}
struct Sources<'a> {
    backend: &'a Backend,
    ids: &'a [FileId],
    gate: PublicationGate,
}
impl core::archive::Sources for Sources<'_> {
    type Reader = Reader;
    fn open(&mut self, index: usize) -> core::Result<Self::Reader> {
        self.gate.check().map_err(core::io_error)?;
        let id = *self
            .ids
            .get(index)
            .ok_or_else(|| core::error("invalid-selection", "Archive source index is invalid."))?;
        let selected = self
            .backend
            .opened(id)
            .map_err(|e| core::error("source", e))?;
        Ok(reader(selected, &self.gate))
    }
}
fn inspector_fields(value: serde_json::Value) -> Vec<model::InspectorField> {
    const FIELDS: &[(&str, &str)] = &[
        ("binary", "Binary"),
        ("uint8", "Unsigned 8-bit"),
        ("int8", "Signed 8-bit"),
        ("uint16LE", "Unsigned 16-bit LE"),
        ("uint16BE", "Unsigned 16-bit BE"),
        ("int16LE", "Signed 16-bit LE"),
        ("int16BE", "Signed 16-bit BE"),
        ("uint32LE", "Unsigned 32-bit LE"),
        ("uint32BE", "Unsigned 32-bit BE"),
        ("int32LE", "Signed 32-bit LE"),
        ("int32BE", "Signed 32-bit BE"),
        ("float32LE", "Float 32-bit LE"),
        ("int64LE", "Signed 64-bit LE"),
        ("float64LE", "Float 64-bit LE"),
    ];
    FIELDS
        .iter()
        .filter_map(|(key, label)| {
            value.get(*key).map(|v| model::InspectorField {
                label,
                exact: v
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| v.to_string()),
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "backend_tests.rs"]
mod tests;
