//! ZIP operations on supplied handles. Host owns staging and destination safety.
use super::*;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek, SeekFrom, Write};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

pub const MAX_DIRECTORY_BYTES: u64 = 32 * 1024 * 1024;
fn invalid(message: impl Into<String>) -> Error {
    error("invalid-archive", message)
}
fn zip_error(e: zip::result::ZipError) -> Error {
    invalid(e.to_string())
}
fn le16(b: &[u8], at: usize) -> Result<u16> {
    let a = b
        .get(at..at + 2)
        .ok_or_else(|| invalid("Truncated ZIP metadata."))?;
    Ok(u16::from_le_bytes([a[0], a[1]]))
}
fn le32(b: &[u8], at: usize) -> Result<u32> {
    let a = b
        .get(at..at + 4)
        .ok_or_else(|| invalid("Truncated ZIP metadata."))?;
    Ok(u32::from_le_bytes([a[0], a[1], a[2], a[3]]))
}
fn le64(b: &[u8], at: usize) -> Result<u64> {
    let a = b
        .get(at..at + 8)
        .ok_or_else(|| invalid("Truncated ZIP metadata."))?;
    Ok(u64::from_le_bytes([
        a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7],
    ]))
}
fn exact(reader: &mut impl Read, b: &mut [u8], control: &mut impl Control) -> Result<()> {
    if read_filled(reader, b, control)? == b.len() {
        Ok(())
    } else {
        Err(invalid("Truncated ZIP metadata."))
    }
}
/// Bound metadata before ZipArchive allocates its central-directory map. Supports
/// ordinary and ZIP64 single-disk archives, with no file-content buffering.
pub fn preflight(reader: &mut (impl Read + Seek), control: &mut impl Control) -> Result<usize> {
    Ok(preflight_layout(reader, control)?.count)
}
struct Layout {
    count: usize,
    end_record: u64,
}
fn preflight_layout(reader: &mut (impl Read + Seek), control: &mut impl Control) -> Result<Layout> {
    control.check()?;
    let length = reader.seek(SeekFrom::End(0)).map_err(io_error)?;
    if length < 22 {
        return Err(invalid("ZIP end record is missing."));
    }
    let tail_len = length.min(65_557) as usize;
    reader
        .seek(SeekFrom::Start(length - tail_len as u64))
        .map_err(io_error)?;
    let mut tail = vec![0u8; tail_len];
    exact(reader, &mut tail, control)?;
    let mut candidates = (0..=tail_len - 22).rev().filter(|&at| {
        tail.get(at..at + 4) == Some(b"PK\x05\x06")
            && le16(&tail, at + 20).is_ok_and(|n| at + 22 + n as usize == tail_len)
    });
    let pos = candidates
        .next()
        .ok_or_else(|| invalid("ZIP end record is missing or truncated."))?;
    if candidates.next().is_some() {
        return Err(invalid(
            "Ambiguous ZIP: multiple end records claim the same archive end.",
        ));
    }
    let end_at = length - tail_len as u64 + pos as u64;
    let end = &tail[pos..];
    if le16(end, 4)? != 0 || le16(end, 6)? != 0 || le16(end, 8)? != le16(end, 10)? {
        return Err(invalid("Multi-disk ZIP archives are unsupported."));
    }
    let (mut count, mut directory_size, mut directory_at) = (
        le16(end, 10)? as u64,
        le32(end, 12)? as u64,
        le32(end, 16)? as u64,
    );
    let mut records_begin = end_at;
    if count == u16::MAX as u64
        || directory_size == u32::MAX as u64
        || directory_at == u32::MAX as u64
    {
        let locator_at = end_at
            .checked_sub(20)
            .ok_or_else(|| invalid("ZIP64 locator is missing."))?;
        reader.seek(SeekFrom::Start(locator_at)).map_err(io_error)?;
        let mut locator = [0u8; 20];
        exact(reader, &mut locator, control)?;
        if &locator[..4] != b"PK\x06\x07" || le32(&locator, 4)? != 0 || le32(&locator, 16)? != 1 {
            return Err(invalid("Invalid or multi-disk ZIP64 locator."));
        }
        let zip64_at = le64(&locator, 8)?;
        if zip64_at.checked_add(56).is_none_or(|n| n > locator_at) {
            return Err(invalid("ZIP64 end record is outside the archive."));
        }
        reader.seek(SeekFrom::Start(zip64_at)).map_err(io_error)?;
        let mut record = [0u8; 56];
        exact(reader, &mut record, control)?;
        let size = le64(&record, 4)?;
        if &record[..4] != b"PK\x06\x06"
            || size < 44
            || size > MAX_DIRECTORY_BYTES
            || zip64_at.checked_add(12).and_then(|v| v.checked_add(size)) != Some(locator_at)
            || le32(&record, 16)? != 0
            || le32(&record, 20)? != 0
            || le64(&record, 24)? != le64(&record, 32)?
        {
            return Err(invalid("Invalid ZIP64 end record."));
        }
        count = le64(&record, 32)?;
        directory_size = le64(&record, 40)?;
        directory_at = le64(&record, 48)?;
        records_begin = zip64_at;
    }
    let directory_end = directory_at
        .checked_add(directory_size)
        .ok_or_else(|| invalid("ZIP directory bounds overflow."))?;
    if directory_end > records_begin
        || count > directory_size / 46
        || (count == 0 && directory_size != 0)
    {
        return Err(invalid("ZIP central-directory bounds are inconsistent."));
    }
    if count > MAX_ENTRIES as u64 || directory_size > MAX_DIRECTORY_BYTES {
        return Err(error(
            "resource-limit",
            "ZIP directory exceeds 100,000 entries or 32 MiB metadata.",
        ));
    }
    reader
        .seek(SeekFrom::Start(directory_at))
        .map_err(io_error)?;
    let mut at = directory_at;
    for _ in 0..count {
        let mut record = [0u8; 46];
        exact(reader, &mut record, control)?;
        if &record[..4] != b"PK\x01\x02" {
            return Err(invalid("Invalid central-directory entry."));
        }
        let variable =
            le16(&record, 28)? as u64 + le16(&record, 30)? as u64 + le16(&record, 32)? as u64;
        at = at
            .checked_add(46)
            .and_then(|n| n.checked_add(variable))
            .ok_or_else(|| invalid("ZIP directory entry overflows."))?;
        if at > directory_end {
            return Err(invalid("ZIP directory entry exceeds its declared bounds."));
        }
        if le16(&record, 34)? != 0 {
            return Err(invalid("Multi-disk ZIP entries are unsupported."));
        }
        reader.seek(SeekFrom::Start(at)).map_err(io_error)?;
    }
    if at != directory_end {
        return Err(invalid(
            "ZIP central-directory length does not match its entries.",
        ));
    }
    reader.seek(SeekFrom::Start(0)).map_err(io_error)?;
    Ok(Layout {
        count: count as usize,
        end_record: end_at,
    })
}
pub fn safe_member(name: &str, directory: bool) -> Result<()> {
    let trimmed = if directory {
        name.strip_suffix('/').unwrap_or(name)
    } else {
        name
    };
    if name.is_empty()
        || name.len() > 4096
        || name.starts_with('/')
        || name.contains(['\\', ':'])
        || name.chars().any(char::is_control)
        || trimmed.is_empty()
        || (!directory && name.ends_with('/'))
    {
        return Err(error(
            "unsafe-path",
            "Archive member must be a safe relative path, not an absolute path, link or control sequence.",
        ));
    }
    for part in trimmed.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.ends_with([' ', '.']) {
            return Err(error(
                "unsafe-path",
                "Archive member contains an unsafe path component.",
            ));
        }
        let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
        if ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
            || ((stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.len() == 4
                && matches!(stem.as_bytes()[3], b'1'..=b'9'))
        {
            return Err(error(
                "unsafe-path",
                "Archive member uses a reserved device filename.",
            ));
        }
    }
    Ok(())
}
#[derive(Clone, Debug, Serialize)]
pub struct Member {
    pub path: String,
    pub size: u64,
    pub directory: bool,
}
pub fn validate_manifest(entries: &[Member]) -> Result<u64> {
    if entries.len() > MAX_ENTRIES {
        return Err(error(
            "resource-limit",
            "Archive has more than100,000members.",
        ));
    }
    let (mut total, mut bytes) = (0u64, 0usize);
    let mut paths = BTreeMap::new();
    for entry in entries {
        safe_member(&entry.path, entry.directory)?;
        if entry.directory && entry.size != 0 {
            return Err(error(
                "invalid-metadata",
                "Directory entries cannot contain file bytes.",
            ));
        }
        let name = entry.path.trim_end_matches('/').to_owned();
        if paths.insert(name, entry.directory).is_some() {
            return Err(error(
                "duplicate-path",
                "Archive contains duplicate file/directory names.",
            ));
        }
        bytes = bytes
            .checked_add(256 + entry.path.len() * 3)
            .ok_or_else(|| error("resource-limit", "Archive path budget overflow."))?;
        if bytes > MAX_METADATA_BYTES {
            return Err(error(
                "resource-limit",
                "Archive manifest exceeds 32 MiB metadata.",
            ));
        }
        total = add(total, entry.size)?;
    }
    for name in paths.keys() {
        let mut prefix = name.as_str();
        while let Some((parent, _)) = prefix.rsplit_once('/') {
            if paths.get(parent) == Some(&false) {
                return Err(error(
                    "duplicate-path",
                    "A file member is also used as a parent directory.",
                ));
            }
            prefix = parent;
        }
    }
    Ok(total)
}
fn options(level: u8) -> Result<SimpleFileOptions> {
    if ![0, 1, 6, 9].contains(&level) {
        return Err(error(
            "invalid-option",
            "Choose Store0, Fast1, Balanced6 or Smallest9.",
        ));
    }
    let method = if level == 0 {
        CompressionMethod::Stored
    } else {
        CompressionMethod::Deflated
    };
    Ok(SimpleFileOptions::default()
        .compression_method(method)
        .compression_level(if level == 0 { None } else { Some(level as i64) })
        .large_file(true))
}
pub trait Sources {
    type Reader: Read;
    fn open(&mut self, index: usize) -> Result<Self::Reader>;
}
pub fn create<W: Write + Seek>(
    writer: W,
    entries: &[Member],
    sources: &mut impl Sources,
    level: u8,
    control: &mut impl Control,
) -> Result<W> {
    validate_manifest(entries)?;
    let options = options(level)?;
    control.check()?;
    let mut zip = ZipWriter::new(writer);
    for (index, entry) in entries.iter().enumerate() {
        control.check()?;
        if entry.directory {
            zip.add_directory(&entry.path, options).map_err(zip_error)?;
        } else {
            let mut source = sources.open(index)?;
            zip.start_file(&entry.path, options).map_err(zip_error)?;
            stream_exact(&mut source, entry.size, control, |bytes| {
                zip.write_all(bytes).map_err(io_error)
            })?;
        }
    }
    control.check()?;
    zip.finish().map_err(zip_error)
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntry {
    pub index: usize,
    pub path: String,
    pub size: u64,
    pub compressed_size: u64,
    pub directory: bool,
    pub method: u16,
    pub modified: Option<String>,
    pub crc32: u32,
    pub encrypted: bool,
    pub unavailable: Option<Error>,
}
pub struct Archive<R: Read + Seek> {
    zip: ZipArchive<R>,
    entries: Vec<ArchiveEntry>,
    identity: [u8; 32],
}
#[derive(Clone, Debug)]
pub struct Selection {
    indices: Vec<usize>,
    membership: BTreeSet<usize>,
    pub expanded_bytes: u64,
    identity: [u8; 32],
}
impl Selection {
    pub fn indices(&self) -> &[usize] {
        &self.indices
    }
}
impl<R: Read + Seek> Archive<R> {
    pub fn open(mut reader: R, control: &mut impl Control) -> Result<Self> {
        let layout = preflight_layout(&mut reader, control)?;
        let expected = layout.count;
        let config = zip::read::Config {
            archive_offset: zip::read::ArchiveOffset::Known(0),
            max_files: Some(MAX_ENTRIES),
            max_directory_bytes: Some(MAX_DIRECTORY_BYTES),
            strict_end_record: Some(layout.end_record),
        };
        let mut zip = ZipArchive::with_config(config, reader).map_err(zip_error)?;
        if zip.len() != expected {
            return Err(invalid(
                "ZIP parser and central-directory entry counts disagree.",
            ));
        }
        let mut entries = Vec::with_capacity(expected);
        let mut metadata = 0usize;
        for index in 0..zip.len() {
            control.check()?;
            let file = zip.by_index_raw(index).map_err(zip_error)?;
            let path = file.name().to_owned();
            let directory = file.is_dir();
            let encrypted = file.encrypted();
            let kind = file.unix_mode().map(|m| m & 0o170000).unwrap_or(0);
            let unavailable = if !matches!(kind, 0 | 0o100000 | 0o040000) {
                Some(error(
                    "unsafe-entry-type",
                    "Symlinks and special archive entries cannot be extracted.",
                ))
            } else if let Err(e) = safe_member(&path, directory) {
                Some(e)
            } else if encrypted {
                Some(error(
                    "encrypted",
                    "Encrypted ZIP entries are unsupported; no password is requested.",
                ))
            } else if !matches!(
                file.compression(),
                CompressionMethod::Stored | CompressionMethod::Deflated
            ) {
                Some(error(
                    "unsupported-method",
                    "Only Stored and Deflate ZIP entries can be extracted.",
                ))
            } else {
                None
            };
            metadata = metadata
                .checked_add(256 + path.len() * 3)
                .ok_or_else(|| error("resource-limit", "Archive metadata overflow."))?;
            if metadata > MAX_METADATA_BYTES {
                return Err(error(
                    "resource-limit",
                    "Decoded archive metadata exceeds 32 MiB.",
                ));
            }
            #[allow(deprecated)]
            let method = file.compression().to_u16();
            entries.push(ArchiveEntry {
                index,
                path,
                size: file.size(),
                compressed_size: file.compressed_size(),
                directory,
                method,
                modified: file.last_modified().map(|d| d.to_string()),
                crc32: file.crc32(),
                encrypted,
                unavailable,
            });
        }
        let mut identity = Sha256::new();
        for e in &entries {
            identity.update((e.path.len() as u64).to_le_bytes());
            identity.update(e.path.as_bytes());
            identity.update(e.size.to_le_bytes());
            identity.update(e.compressed_size.to_le_bytes());
            identity.update(e.crc32.to_le_bytes());
            identity.update(e.method.to_le_bytes());
            identity.update([u8::from(e.directory), u8::from(e.encrypted)]);
        }
        Ok(Self {
            zip,
            entries,
            identity: identity.finalize().into(),
        })
    }
    pub fn entries(&self) -> &[ArchiveEntry] {
        &self.entries
    }
    /// Validates every selected member before any destination is created. Filter
    /// visibility never implicitly changes this explicit selection.
    pub fn prepare_selection(&self, indices: &[usize], expanded_budget: u64) -> Result<Selection> {
        if indices.len() > MAX_ENTRIES {
            return Err(error("resource-limit", "Too many selected ZIP entries."));
        }
        let mut seen = BTreeSet::new();
        let mut manifest = Vec::with_capacity(indices.len());
        for &index in indices {
            if !seen.insert(index) {
                return Err(error(
                    "duplicate-path",
                    "ZIP selection includes the same entry twice.",
                ));
            }
            let entry = self
                .entries
                .get(index)
                .ok_or_else(|| error("invalid-option", "Selected ZIP entry does not exist."))?;
            if let Some(e) = &entry.unavailable {
                return Err(e.clone());
            }
            manifest.push(Member {
                path: entry.path.clone(),
                size: entry.size,
                directory: entry.directory,
            });
        }
        let expanded_bytes = validate_manifest(&manifest)?;
        if expanded_bytes > expanded_budget {
            return Err(error(
                "expansion-budget",
                "Selected expanded bytes exceed the explicit extraction budget.",
            ));
        }
        Ok(Selection {
            indices: indices.to_vec(),
            membership: seen,
            expanded_bytes,
            identity: self.identity,
        })
    }
    /// Caller creates an owned staging output only after prepare_selection. The
    /// returned byte count is verified against declared size and library CRC.
    pub fn extract_file(
        &mut self,
        selection: &Selection,
        index: usize,
        writer: &mut impl Write,
        control: &mut impl Control,
    ) -> Result<u64> {
        if selection.identity != self.identity || !selection.membership.contains(&index) {
            return Err(error(
                "invalid-option",
                "Entry is not in this archive's validated selection.",
            ));
        }
        let metadata = self
            .entries
            .get(index)
            .ok_or_else(|| invalid("Archive entry disappeared."))?;
        if metadata.directory {
            return Err(error(
                "invalid-option",
                "Create selected directory entries without a file writer.",
            ));
        }
        if let Some(e) = &metadata.unavailable {
            return Err(e.clone());
        }
        let size = metadata.size;
        let mut file = self.zip.by_index(index).map_err(zip_error)?;
        stream_exact(&mut file, size, control, |bytes| {
            writer.write_all(bytes).map_err(io_error)
        })?;
        Ok(size)
    }
    /// Repack selected safe members only. No temporary uncompressed tree needed.
    pub fn as_zip<W: Write + Seek>(
        &mut self,
        selection: &Selection,
        writer: W,
        level: u8,
        control: &mut impl Control,
    ) -> Result<W> {
        if selection.identity != self.identity {
            return Err(error(
                "invalid-option",
                "Selection belongs to another archive.",
            ));
        }
        let checked = self.prepare_selection(&selection.indices, selection.expanded_bytes)?;
        let options = options(level)?;
        let mut output = ZipWriter::new(writer);
        for index in checked.indices {
            control.check()?;
            let entry = self.entries[index].clone();
            if entry.directory {
                output
                    .add_directory(&entry.path, options)
                    .map_err(zip_error)?;
            } else {
                output.start_file(&entry.path, options).map_err(zip_error)?;
                self.extract_file(selection, index, &mut output, control)?;
            }
        }
        control.check()?;
        output.finish().map_err(zip_error)
    }
}
