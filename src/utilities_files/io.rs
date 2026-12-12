//! Mac file-tool host boundary for explicit native selections.
//! No serialized paths confer authority. Only the trusted native selection
//! adapter may construct the explicit selection/output authorization tokens.
#![forbid(unsafe_code)]

use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{self, AtFlags, Dir, FileType, Mode, OFlags, RenameFlags};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::FileExt;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

const MAX_ENTRIES: usize = 100_000;
const MAX_METADATA: usize = 32 * 1024 * 1024;
const MAX_DEPTH: usize = 64;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
fn changed() -> io::Error {
    io::Error::other("Selected source changed; retry the operation.")
}
fn cancelled() -> io::Error {
    io::Error::new(
        io::ErrorKind::Interrupted,
        "Operation cancelled or superseded.",
    )
}
fn ordinary_name(name: &OsStr) -> io::Result<()> {
    let bytes = name.as_bytes();
    if bytes.is_empty()
        || bytes == b"."
        || bytes == b".."
        || bytes.contains(&0)
        || bytes.contains(&b'/')
        || bytes.len() > 255
    {
        return Err(invalid("Expected one ordinary filename component."));
    }
    Ok(())
}
fn read_flags() -> OFlags {
    OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK
}
fn open_directory_at(parent: impl AsFd, name: &OsStr) -> io::Result<OwnedFd> {
    ordinary_name(name)?;
    Ok(fs::openat(
        parent,
        name,
        read_flags() | OFlags::DIRECTORY,
        Mode::empty(),
    )?)
}
fn absolute_directory(path: &Path) -> io::Result<OwnedFd> {
    if !path.is_absolute() {
        return Err(invalid("Native selection must provide an absolute path."));
    }
    let mut current = fs::open("/", read_flags() | OFlags::DIRECTORY, Mode::empty())?;
    for component in path.components() {
        match component {
            Component::RootDir => {}
            Component::Normal(name) => current = open_directory_at(&current, name)?,
            _ => return Err(invalid("Selection path contains an unsupported component.")),
        }
    }
    Ok(current)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub device: u64,
    pub inode: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub identity: Identity,
    pub kind: FileType,
    pub length: u64,
    pub modified: (i64, i64),
    pub changed: (i64, i64),
}
fn stamp(stat: fs::Stat) -> io::Result<Stamp> {
    Ok(Stamp {
        identity: Identity {
            device: stat.st_dev as u64,
            inode: stat.st_ino as u64,
        },
        kind: FileType::from_raw_mode(stat.st_mode),
        length: u64::try_from(stat.st_size).map_err(|_| invalid("Negative file size."))?,
        modified: (stat.st_mtime as i64, stat.st_mtime_nsec as i64),
        changed: (stat.st_ctime as i64, stat.st_ctime_nsec as i64),
    })
}
fn fd_stamp(fd: impl AsFd) -> io::Result<Stamp> {
    stamp(fs::fstat(fd)?)
}
fn named_stamp(parent: impl AsFd, name: &OsStr) -> io::Result<Stamp> {
    ordinary_name(name)?;
    stamp(fs::statat(parent, name, AtFlags::SYMLINK_NOFOLLOW)?)
}

/// This constructor must be called only by trusted native picker/drop handling.
/// It is deliberately not Deserialize, and a public request path is not enough.
pub struct ExplicitSelection {
    path: PathBuf,
}
impl ExplicitSelection {
    pub fn from_native_selection(path: PathBuf) -> io::Result<Self> {
        if !path.is_absolute() {
            return Err(invalid("Selection is not absolute."));
        }
        Ok(Self { path })
    }
    pub fn open_file(self) -> io::Result<SelectedFile> {
        let name = self
            .path
            .file_name()
            .ok_or_else(|| invalid("No selected filename."))?
            .to_owned();
        let parent = absolute_directory(
            self.path
                .parent()
                .ok_or_else(|| invalid("No selected parent."))?,
        )?;
        SelectedFile::open_at(parent, name, None)
    }
    pub fn open_directory(self) -> io::Result<SelectedRoot> {
        let fd = absolute_directory(&self.path)?;
        let initial = fd_stamp(&fd)?;
        Ok(SelectedRoot { fd, initial })
    }
}

pub struct SelectedFile {
    file: File,
    parent: OwnedFd,
    name: OsString,
    initial: Stamp,
}
impl SelectedFile {
    fn open_at(parent: OwnedFd, name: OsString, expected: Option<Stamp>) -> io::Result<Self> {
        ordinary_name(&name)?;
        let before = named_stamp(&parent, &name)?;
        if before.kind != FileType::RegularFile {
            return Err(invalid(
                "Choose a regular file, not a link or special file.",
            ));
        }
        let file: File = fs::openat(&parent, &name, read_flags(), Mode::empty())?.into();
        let initial = fd_stamp(&file)?;
        if initial.kind != FileType::RegularFile {
            return Err(invalid(
                "Choose a regular file, not a link or special file.",
            ));
        }
        if initial != before || expected.is_some_and(|value| value != initial) {
            return Err(changed());
        }
        let selected = Self {
            file,
            parent,
            name,
            initial,
        };
        selected.validate()?;
        Ok(selected)
    }
    pub fn initial_stamp(&self) -> Stamp {
        self.initial
    }
    pub fn validate(&self) -> io::Result<()> {
        if fd_stamp(&self.file)? != self.initial
            || named_stamp(&self.parent, &self.name)? != self.initial
        {
            return Err(changed());
        }
        Ok(())
    }
    /// Core algorithms must still read only the observed size and detect EOF/growth.
    pub fn with_validated<T>(
        &mut self,
        operation: impl FnOnce(&mut File, u64) -> io::Result<T>,
    ) -> io::Result<T> {
        self.validate()?;
        let result = operation(&mut self.file, self.initial.length)?;
        self.validate()?;
        Ok(result)
    }
    /// Immutable access permits two operands, including the same selection ID.
    /// Use `FileCursor` for each reader: cloning a File shares its seek position.
    pub fn with_validated_ref<T>(
        &self,
        operation: impl FnOnce(&File, u64) -> io::Result<T>,
    ) -> io::Result<T> {
        self.validate()?;
        let result = operation(&self.file, self.initial.length)?;
        self.validate()?;
        Ok(result)
    }
}

/// A position-independent borrowed reader. `read_at` never changes the retained
/// File's shared OS seek offset; each cursor starts at zero and owns its offset.
/// Wrap in the host cancellation reader before calling ZIP/core algorithms.
pub struct FileCursor<'a> {
    file: &'a File,
    position: u64,
}
impl<'a> FileCursor<'a> {
    pub fn new(file: &'a File) -> Self {
        Self { file, position: 0 }
    }
    pub fn position(&self) -> u64 {
        self.position
    }
}
impl Read for FileCursor<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        let requested =
            u64::try_from(bytes.len()).map_err(|_| invalid("Read length exceeds u64."))?;
        self.position
            .checked_add(requested)
            .ok_or_else(|| invalid("Read position exceeds u64."))?;
        // macOS pread uses signed off_t; fail explicitly rather than casting an
        // unrepresentable u64 offset into a negative platform offset.
        i64::try_from(self.position)
            .map_err(|_| invalid("Read position exceeds platform file offsets."))?;
        let count = self.file.read_at(bytes, self.position)?;
        self.position = self
            .position
            .checked_add(count as u64)
            .ok_or_else(|| invalid("Read position exceeds u64."))?;
        Ok(count)
    }
}
impl Seek for FileCursor<'_> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let position = match from {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self.file.metadata()?.len().checked_add_signed(delta),
        }
        .ok_or_else(|| invalid("Seek would exceed the unsigned file-position range."))?;
        self.position = position;
        Ok(position)
    }
    fn stream_position(&mut self) -> io::Result<u64> {
        Ok(self.position)
    }
}

pub struct SelectedRoot {
    fd: OwnedFd,
    initial: Stamp,
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub components: Vec<OsString>,
    pub stamp: Stamp,
}
#[derive(Debug)]
pub struct Skipped {
    pub components: Vec<OsString>,
    pub reason: &'static str,
}
pub struct ScanReport {
    pub entries: Vec<Entry>,
    pub skipped: Vec<Skipped>,
    pub examined: usize,
}
impl ScanReport {
    pub fn complete(&self) -> bool {
        self.skipped.is_empty()
    }
}
#[derive(Clone, Copy)]
pub struct Limits {
    pub entries: usize,
    pub metadata_bytes: usize,
    pub depth: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            entries: MAX_ENTRIES,
            metadata_bytes: MAX_METADATA,
            depth: MAX_DEPTH,
        }
    }
}
impl Limits {
    fn validate(self) -> io::Result<Self> {
        if self.entries == 0
            || self.entries > MAX_ENTRIES
            || self.metadata_bytes == 0
            || self.metadata_bytes > MAX_METADATA
            || self.depth == 0
            || self.depth > MAX_DEPTH
        {
            return Err(invalid("Traversal limits exceed the host budget."));
        }
        Ok(self)
    }
}
struct ScanFrame {
    fd: OwnedFd,
    iterator: Dir,
    components: Vec<OsString>,
    before: Stamp,
}
fn scan_frame(fd: OwnedFd, components: Vec<OsString>) -> io::Result<ScanFrame> {
    let before = fd_stamp(&fd)?;
    Ok(ScanFrame {
        iterator: Dir::read_from(&fd)?,
        fd,
        components,
        before,
    })
}
fn name_cost(components: &[OsString]) -> io::Result<usize> {
    components.iter().try_fold(256usize, |total, name| {
        total
            .checked_add(name.as_bytes().len())
            .and_then(|n| n.checked_add(32))
            .ok_or_else(|| invalid("Metadata accounting overflow."))
    })
}
impl SelectedRoot {
    /// Validate a retained manifest file or directory through the authorized
    /// root. Nested directory changes need this check even if root mtime is stable.
    pub fn validate_entry(&self, entry: &Entry) -> io::Result<()> {
        let (leaf, parents) = entry
            .components
            .split_last()
            .ok_or_else(|| invalid("Empty member path."))?;
        let mut parent = fs::openat(
            &self.fd,
            ".",
            read_flags() | OFlags::DIRECTORY,
            Mode::empty(),
        )?;
        for component in parents {
            parent = open_directory_at(&parent, component)?;
        }
        if named_stamp(&parent, leaf)? != entry.stamp {
            return Err(changed());
        }
        Ok(())
    }
    pub fn identity(&self) -> Identity {
        self.initial.identity
    }
    pub fn validate(&self) -> io::Result<()> {
        if fd_stamp(&self.fd)? != self.initial {
            return Err(changed());
        }
        Ok(())
    }
    pub fn reopen(&self, entry: &Entry) -> io::Result<SelectedFile> {
        let (leaf, parents) = entry
            .components
            .split_last()
            .ok_or_else(|| invalid("Empty member path."))?;
        let mut parent = fs::openat(
            &self.fd,
            ".",
            read_flags() | OFlags::DIRECTORY,
            Mode::empty(),
        )?;
        for component in parents {
            parent = open_directory_at(&parent, component)?;
        }
        SelectedFile::open_at(parent, leaf.clone(), Some(entry.stamp))
    }
    pub fn scan(&self, limits: Limits, job: &JobControl) -> io::Result<ScanReport> {
        let limits = limits.validate()?;
        self.validate()?;
        let root = fs::openat(
            &self.fd,
            ".",
            read_flags() | OFlags::DIRECTORY,
            Mode::empty(),
        )?;
        let mut stack = vec![scan_frame(root, Vec::new())?];
        let mut report = ScanReport {
            entries: Vec::new(),
            skipped: Vec::new(),
            examined: 0,
        };
        let mut accounted = 0usize;
        while !stack.is_empty() {
            job.check()?;
            let frame = stack
                .last_mut()
                .ok_or_else(|| invalid("Missing traversal frame."))?;
            let next = frame.iterator.read();
            let Some(next) = next else {
                if fd_stamp(&frame.fd)? != frame.before {
                    return Err(changed());
                }
                stack.pop();
                continue;
            };
            let dir_entry = next?;
            let raw = dir_entry.file_name().to_bytes();
            if raw == b"." || raw == b".." {
                continue;
            }
            report.examined = report
                .examined
                .checked_add(1)
                .ok_or_else(|| invalid("Entry count overflow."))?;
            if report.examined > limits.entries {
                return Err(invalid("Directory entry limit exceeded."));
            }
            let name = OsString::from_vec(raw.to_vec());
            let mut components = frame.components.clone();
            components.push(name.clone());
            accounted = accounted
                .checked_add(name_cost(&components)?)
                .ok_or_else(|| invalid("Metadata overflow."))?;
            if accounted > limits.metadata_bytes {
                return Err(invalid("Directory metadata limit exceeded."));
            }
            let observed = match named_stamp(&frame.fd, &name) {
                Ok(value) => value,
                Err(_) => {
                    report.skipped.push(Skipped {
                        components,
                        reason: "Entry unavailable during traversal",
                    });
                    continue;
                }
            };
            match observed.kind {
                FileType::RegularFile => report.entries.push(Entry {
                    components,
                    stamp: observed,
                }),
                FileType::Directory => {
                    if components.len() > limits.depth {
                        return Err(invalid("Directory depth limit exceeded."));
                    }
                    let child = match open_directory_at(&frame.fd, &name) {
                        Ok(value) => value,
                        Err(_) => {
                            report.skipped.push(Skipped {
                                components,
                                reason: "Directory unavailable or changed",
                            });
                            continue;
                        }
                    };
                    if fd_stamp(&child)? != observed {
                        return Err(changed());
                    }
                    if stack
                        .iter()
                        .any(|ancestor| ancestor.before.identity == observed.identity)
                    {
                        return Err(invalid("Directory ancestor cycle detected."));
                    }
                    report.entries.push(Entry {
                        components: components.clone(),
                        stamp: observed,
                    });
                    stack.push(scan_frame(child, components)?);
                }
                _ => report.skipped.push(Skipped {
                    components,
                    reason: "Symlink or special entry skipped",
                }),
            }
            job.progress(Progress {
                processed: report.examined as u64,
                total: None,
            })?;
        }
        self.validate()?;
        Ok(report)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Running,
    Cancelled,
    Committing,
    Published,
    Failed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub processed: u64,
    pub total: Option<u64>,
}
struct JobState {
    generation: u64,
    phase: Phase,
    progress: Option<Progress>,
}
#[derive(Clone)]
pub struct JobControl {
    state: Arc<Mutex<JobState>>,
    generation: u64,
}
/// One shared gate for controller cancellation and irreversible publication.
pub type PublicationGate = JobControl;
impl JobControl {
    pub fn new(generation: u64) -> Self {
        Self {
            state: Arc::new(Mutex::new(JobState {
                generation,
                phase: Phase::Running,
                progress: None,
            })),
            generation,
        }
    }
    fn state(&self) -> io::Result<std::sync::MutexGuard<'_, JobState>> {
        self.state
            .lock()
            .map_err(|_| io::Error::other("Job state unavailable."))
    }
    pub fn phase(&self) -> io::Result<Phase> {
        Ok(self.state()?.phase)
    }
    pub fn check(&self) -> io::Result<()> {
        let state = self.state()?;
        if state.generation != self.generation || state.phase != Phase::Running {
            return Err(cancelled());
        }
        Ok(())
    }
    /// False means the commit point was already crossed; do not promise cancellation.
    pub fn cancel(&self) -> io::Result<bool> {
        let mut state = self.state()?;
        if state.phase == Phase::Running {
            state.phase = Phase::Cancelled;
            return Ok(true);
        }
        Ok(state.phase == Phase::Cancelled)
    }
    pub fn request_cancel(&self) -> io::Result<bool> {
        self.cancel()
    }
    pub fn is_cancelled(&self) -> bool {
        self.state().map_or(true, |state| {
            state.phase == Phase::Cancelled || state.generation != self.generation
        })
    }
    pub fn supersede(&self, generation: u64) -> io::Result<bool> {
        let mut state = self.state()?;
        if state.phase != Phase::Running {
            return Ok(false);
        }
        state.generation = generation;
        state.phase = Phase::Cancelled;
        Ok(true)
    }
    pub fn progress(&self, progress: Progress) -> io::Result<()> {
        let mut state = self.state()?;
        if state.generation != self.generation || state.phase != Phase::Running {
            return Err(cancelled());
        }
        state.progress = Some(progress);
        Ok(())
    }
    pub fn take_progress(&self) -> io::Result<Option<Progress>> {
        Ok(self.state()?.progress.take())
    }
    pub fn begin_commit(&self) -> io::Result<()> {
        let mut state = self.state()?;
        if state.generation != self.generation || state.phase != Phase::Running {
            return Err(cancelled());
        }
        state.phase = Phase::Committing;
        Ok(())
    }
    pub fn mark_published(&self) -> io::Result<()> {
        let mut state = self.state()?;
        if state.phase != Phase::Committing {
            return Err(invalid("Publication did not cross the commit gate."));
        }
        state.phase = Phase::Published;
        Ok(())
    }
    pub fn mark_failed(&self) -> io::Result<()> {
        let mut state = self.state()?;
        if matches!(state.phase, Phase::Running | Phase::Committing) {
            state.phase = Phase::Failed;
        }
        Ok(())
    }
}

/// Only trusted native Save handling constructs this token. It never authorizes overwrite.
pub struct OutputAuthorization {
    parent: OwnedFd,
    final_name: OsString,
}
impl OutputAuthorization {
    pub fn from_native_save(path: PathBuf, source_roots: &[&SelectedRoot]) -> io::Result<Self> {
        let final_name = path
            .file_name()
            .ok_or_else(|| invalid("Output has no filename."))?
            .to_owned();
        ordinary_name(&final_name)?;
        let parent_path = path
            .parent()
            .ok_or_else(|| invalid("Output has no parent."))?;
        let parent = absolute_directory(parent_path)?;
        // Reject another-user/group writable non-sticky parent. This is a conservative
        // permission boundary, not protection against a malicious same-user process.
        let parent_stat = fs::fstat(&parent)?;
        if parent_stat.st_mode & 0o022 != 0 && parent_stat.st_mode & 0o1000 == 0 {
            return Err(invalid("Choose a private or sticky destination directory."));
        }
        let mut at = fs::openat(
            &parent,
            ".",
            read_flags() | OFlags::DIRECTORY,
            Mode::empty(),
        )?;
        for _ in 0..256 {
            let id = fd_stamp(&at)?.identity;
            if source_roots.iter().any(|root| root.identity() == id) {
                return Err(invalid(
                    "Choose an output outside the selected source folder.",
                ));
            }
            let up = fs::openat(&at, "..", read_flags() | OFlags::DIRECTORY, Mode::empty())?;
            if fd_stamp(&up)?.identity == id {
                return Ok(Self { parent, final_name });
            }
            at = up;
        }
        Err(invalid("Destination ancestry exceeds the host limit."))
    }
}
fn stage_name() -> io::Result<OsString> {
    let mut random = [0u8; 16];
    getrandom::fill(&mut random)
        .map_err(|_| io::Error::other("Cannot obtain staging-name randomness."))?;
    let mut name = String::from(".polymath-");
    for byte in random {
        use std::fmt::Write as _;
        write!(&mut name, "{byte:02x}")
            .map_err(|_| io::Error::other("Cannot format stage name."))?;
    }
    name.push_str(".stage");
    Ok(name.into())
}
fn ensure_identity(parent: impl AsFd, name: &OsStr, expected: Identity) -> io::Result<()> {
    if named_stamp(parent, name)?.identity != expected {
        return Err(changed());
    }
    Ok(())
}
pub struct Published {
    pub name: OsString,
    pub durability_warning: bool,
}
pub struct StageFile {
    authorization: OutputAuthorization,
    name: OsString,
    file: File,
    identity: Identity,
    published: bool,
}
impl StageFile {
    pub fn create(authorization: OutputAuthorization, job: &JobControl) -> io::Result<Self> {
        job.check()?;
        for _ in 0..16 {
            let name = stage_name()?;
            let result = fs::openat(
                &authorization.parent,
                &name,
                OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::from_raw_mode(0o600),
            );
            match result {
                Ok(fd) => {
                    let file: File = fd.into();
                    let identity = fd_stamp(&file)?.identity;
                    return Ok(Self {
                        authorization,
                        name,
                        file,
                        identity,
                        published: false,
                    });
                }
                Err(rustix::io::Errno::EXIST) => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Cannot reserve a private stage.",
        ))
    }
    pub fn writer(&mut self) -> &mut File {
        &mut self.file
    }
    pub fn abort(mut self) -> io::Result<()> {
        self.cleanup()?;
        self.published = true;
        Ok(())
    }
    fn cleanup(&self) -> io::Result<()> {
        if self.published {
            return Ok(());
        }
        ensure_identity(&self.authorization.parent, &self.name, self.identity)?;
        Ok(fs::unlinkat(
            &self.authorization.parent,
            &self.name,
            AtFlags::empty(),
        )?)
    }
    pub fn publish(
        mut self,
        job: &JobControl,
        validate_sources: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<Published> {
        job.check()?;
        validate_sources()?;
        self.file.flush()?;
        self.file.sync_all()?;
        ensure_identity(&self.authorization.parent, &self.name, self.identity)?;
        job.begin_commit()?;
        if let Err(error) = fs::renameat_with(
            &self.authorization.parent,
            &self.name,
            &self.authorization.parent,
            &self.authorization.final_name,
            RenameFlags::NOREPLACE,
        ) {
            job.mark_failed()?;
            return Err(error.into());
        }
        self.published = true;
        job.mark_published()?;
        let durability_warning = fs::fsync(&self.authorization.parent).is_err();
        Ok(Published {
            name: self.authorization.final_name.clone(),
            durability_warning,
        })
    }
}
impl Drop for StageFile {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TreeMember {
    index: usize,
    tree: Identity,
}
struct OwnedEntry {
    components: Vec<OsString>,
    identity: Identity,
    kind: FileType,
    written: bool,
}
pub struct StageTree {
    authorization: OutputAuthorization,
    name: OsString,
    root: OwnedFd,
    identity: Identity,
    entries: Vec<OwnedEntry>,
    names: BTreeMap<Vec<OsString>, usize>,
    accounted: usize,
    published: bool,
    sealed: bool,
}
impl StageTree {
    pub fn create(authorization: OutputAuthorization, job: &PublicationGate) -> io::Result<Self> {
        job.check()?;
        for _ in 0..16 {
            let name = stage_name()?;
            match fs::mkdirat(&authorization.parent, &name, Mode::from_raw_mode(0o700)) {
                Ok(()) => {
                    let before = named_stamp(&authorization.parent, &name)?;
                    let root = open_directory_at(&authorization.parent, &name)?;
                    if fd_stamp(&root)? != before {
                        return Err(changed());
                    }
                    return Ok(Self {
                        authorization,
                        name,
                        root,
                        identity: before.identity,
                        entries: Vec::new(),
                        names: BTreeMap::new(),
                        accounted: 0,
                        published: false,
                        sealed: false,
                    });
                }
                Err(rustix::io::Errno::EXIST) => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Cannot reserve a private stage tree.",
        ))
    }
    fn parent_for(&self, components: &[OsString]) -> io::Result<OwnedFd> {
        let mut current = fs::openat(
            &self.root,
            ".",
            read_flags() | OFlags::DIRECTORY,
            Mode::empty(),
        )?;
        for (index, component) in components.iter().enumerate() {
            let key = &components[..=index];
            let journal = self
                .names
                .get(key)
                .and_then(|i| self.entries.get(*i))
                .ok_or_else(|| invalid("Directory is not owned by this stage."))?;
            if journal.kind != FileType::Directory {
                return Err(invalid("Parent is not a directory."));
            }
            let next = open_directory_at(&current, component)?;
            if fd_stamp(&next)?.identity != journal.identity {
                return Err(changed());
            }
            current = next;
        }
        Ok(current)
    }
    fn reserve(
        &mut self,
        components: &[OsString],
        kind: FileType,
        job: &PublicationGate,
    ) -> io::Result<TreeMember> {
        job.check()?;
        if self.sealed {
            return Err(invalid("Stage manifest is already sealed."));
        }
        if components.is_empty() || components.len() > MAX_DEPTH {
            return Err(invalid("Invalid archive path depth."));
        }
        for component in components {
            ordinary_name(component)?;
        }
        if let Some(&index) = self.names.get(components) {
            if kind == FileType::Directory && self.entries[index].kind == kind {
                return Ok(TreeMember {
                    index,
                    tree: self.identity,
                });
            }
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "Duplicate archive member or file/directory conflict.",
            ));
        }
        let new_cost = name_cost(components)?
            .checked_mul(2)
            .ok_or_else(|| invalid("Stage metadata overflow."))?;
        let total = self
            .accounted
            .checked_add(new_cost)
            .ok_or_else(|| invalid("Stage metadata overflow."))?;
        if total > MAX_METADATA || self.entries.len() >= MAX_ENTRIES {
            return Err(invalid("Stage manifest limit exceeded."));
        }
        let (leaf, parents) = components
            .split_last()
            .ok_or_else(|| invalid("Empty archive path."))?;
        let parent = self.parent_for(parents)?;
        let identity = if kind == FileType::Directory {
            fs::mkdirat(&parent, leaf, Mode::from_raw_mode(0o700))?;
            let before = named_stamp(&parent, leaf)?;
            let directory = open_directory_at(&parent, leaf)?;
            if fd_stamp(&directory)? != before {
                return Err(changed());
            }
            before.identity
        } else {
            let file = fs::openat(
                &parent,
                leaf,
                OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::from_raw_mode(0o600),
            )?;
            fd_stamp(&file)?.identity
        };
        let index = self.entries.len();
        self.entries.push(OwnedEntry {
            components: components.to_vec(),
            identity,
            kind,
            written: kind == FileType::Directory,
        });
        self.names.insert(components.to_vec(), index);
        self.accounted = total;
        Ok(TreeMember {
            index,
            tree: self.identity,
        })
    }
    /// Parents must be reserved first; existing exact owned directories are reusable.
    pub fn reserve_directory(
        &mut self,
        components: &[OsString],
        job: &PublicationGate,
    ) -> io::Result<TreeMember> {
        self.reserve(components, FileType::Directory, job)
    }
    pub fn reserve_file(
        &mut self,
        components: &[OsString],
        job: &PublicationGate,
    ) -> io::Result<TreeMember> {
        self.reserve(components, FileType::RegularFile, job)
    }
    /// Close reservation before writing: every selected name must have passed the
    /// actual filesystem collision checks. This also rejects unowned injected names.
    pub fn seal_manifest(&mut self, job: &PublicationGate) -> io::Result<()> {
        job.check()?;
        self.validate_layout(job, false)?;
        self.sealed = true;
        Ok(())
    }
    /// Reserve the entire skeleton before calling this for any member. Each
    /// writer is closed and synced before another is opened; descriptors stay bounded.
    pub fn write_member<T>(
        &mut self,
        member: TreeMember,
        job: &PublicationGate,
        operation: impl FnOnce(&mut File) -> io::Result<T>,
    ) -> io::Result<T> {
        job.check()?;
        if !self.sealed {
            return Err(invalid("Reserve and seal all members before writing."));
        }
        if member.tree != self.identity {
            return Err(invalid("Member belongs to another stage."));
        }
        let entry = self
            .entries
            .get(member.index)
            .ok_or_else(|| invalid("Unknown stage member."))?;
        if entry.kind != FileType::RegularFile || entry.written {
            return Err(invalid("Member is not an unwritten regular file."));
        }
        let (leaf, parents) = entry
            .components
            .split_last()
            .ok_or_else(|| invalid("Empty stage path."))?;
        let parent = self.parent_for(parents)?;
        let mut file: File = fs::openat(
            &parent,
            leaf,
            OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
        )?
        .into();
        if fd_stamp(&file)?.identity != entry.identity {
            return Err(changed());
        }
        let value = operation(&mut file)?;
        job.check()?;
        file.flush()?;
        file.sync_all()?;
        ensure_identity(&parent, leaf, entry.identity)?;
        self.entries[member.index].written = true;
        Ok(value)
    }
    fn validate_layout(&self, job: &PublicationGate, require_written: bool) -> io::Result<()> {
        for entry in &self.entries {
            job.check()?;
            if require_written && !entry.written {
                return Err(invalid(
                    "Not all reserved members were written and verified.",
                ));
            }
            let (leaf, parents) = entry
                .components
                .split_last()
                .ok_or_else(|| invalid("Empty stage path."))?;
            let parent = self.parent_for(parents)?;
            let current = named_stamp(&parent, leaf)?;
            if current.identity != entry.identity || current.kind != entry.kind {
                return Err(changed());
            }
        }
        // Enumerate only known directories; any unrecorded entry rejects the
        // stage instead of being silently included in a published extraction.
        for components in std::iter::once(&[][..]).chain(
            self.entries
                .iter()
                .filter(|entry| entry.kind == FileType::Directory)
                .map(|entry| entry.components.as_slice()),
        ) {
            job.check()?;
            let directory = self.parent_for(components)?;
            let mut listing = Dir::read_from(&directory)?;
            while let Some(entry) = listing.read() {
                job.check()?;
                let entry = entry?;
                let raw = entry.file_name().to_bytes();
                if raw == b"." || raw == b".." {
                    continue;
                }
                let mut key = components.to_vec();
                key.push(OsString::from_vec(raw.to_vec()));
                if !self.names.contains_key(&key) {
                    return Err(invalid("Stage contains an unowned entry."));
                }
            }
        }
        ensure_identity(&self.authorization.parent, &self.name, self.identity)
    }
    fn cleanup(&self) -> io::Result<()> {
        if self.published {
            return Ok(());
        }
        let mut error = None;
        for entry in self.entries.iter().rev() {
            let result = (|| {
                let (leaf, parents) = entry
                    .components
                    .split_last()
                    .ok_or_else(|| invalid("Empty stage path."))?;
                let parent = self.parent_for(parents)?;
                ensure_identity(&parent, leaf, entry.identity)?;
                let flags = if entry.kind == FileType::Directory {
                    AtFlags::REMOVEDIR
                } else {
                    AtFlags::empty()
                };
                Ok::<(), io::Error>(fs::unlinkat(&parent, leaf, flags)?)
            })();
            if let Err(value) = result {
                if error.is_none() {
                    error = Some(value);
                }
            }
        }
        let remove_root = ensure_identity(&self.authorization.parent, &self.name, self.identity)
            .and_then(|_| {
                Ok(fs::unlinkat(
                    &self.authorization.parent,
                    &self.name,
                    AtFlags::REMOVEDIR,
                )?)
            });
        if let Err(value) = remove_root {
            if error.is_none() {
                error = Some(value);
            }
        }
        match error {
            Some(value) => Err(value),
            None => Ok(()),
        }
    }
    pub fn abort(mut self) -> io::Result<()> {
        self.cleanup()?;
        self.published = true;
        Ok(())
    }
    pub fn publish(
        mut self,
        job: &PublicationGate,
        validate_sources: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<Published> {
        job.check()?;
        validate_sources()?;
        if !self.sealed {
            return Err(invalid("Stage manifest has not been sealed."));
        }
        self.validate_layout(job, true)?;
        fs::fsync(&self.root)?;
        job.begin_commit()?;
        if let Err(error) = fs::renameat_with(
            &self.authorization.parent,
            &self.name,
            &self.authorization.parent,
            &self.authorization.final_name,
            RenameFlags::NOREPLACE,
        ) {
            job.mark_failed()?;
            return Err(error.into());
        }
        self.published = true;
        job.mark_published()?;
        let durability_warning = fs::fsync(&self.authorization.parent).is_err();
        Ok(Published {
            name: self.authorization.final_name.clone(),
            durability_warning,
        })
    }
}
impl Drop for StageTree {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

#[cfg(test)]
#[path = "io_tests.rs"]
mod tests;
