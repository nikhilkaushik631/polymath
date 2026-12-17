//! Shared embedded bytes or an open local file, read at offsets without copying the file.

use std::io::{self, Read, Seek, SeekFrom};
use std::sync::Arc;

use craft_media::source::ByteSource;

use crate::{Bytes, Container, MediaError, Result};

#[derive(Clone)]
enum Storage {
    Bytes(Bytes),
    #[cfg(not(target_arch = "wasm32"))]
    File(Arc<std::fs::File>),
}

/// An immutable input identity shared by probes and decoders. A file holds its open handle,
/// so replacing its pathname cannot silently switch an existing player to another file.
#[derive(Clone)]
pub struct Source {
    storage: Storage,
    len: u64,
}

impl Source {
    /// Share existing embedded bytes without copying them.
    pub fn bytes(bytes: Bytes) -> Self {
        Self { len: bytes.len() as u64, storage: Storage::Bytes(bytes) }
    }

    /// Open a regular, nonempty local file. Encoded file length has no application size cap.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn file(path: &std::path::Path) -> Result<Self> {
        let error = |e: io::Error| MediaError::Corrupt(e.to_string());
        if !std::fs::metadata(path).map_err(error)?.is_file() {
            return Err(MediaError::Corrupt("the media source is not a regular file".into()));
        }
        let file = std::fs::File::open(path).map_err(error)?;
        let metadata = file.metadata().map_err(error)?;
        if !metadata.is_file() || metadata.len() == 0 {
            return Err(MediaError::Corrupt("the media source must be a nonempty regular file".into()));
        }
        Ok(Self { storage: Storage::File(Arc::new(file)), len: metadata.len() })
    }

    /// Encoded input length, captured when the source was opened.
    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Stable identity while any clone retains this input. Byte identities match the older
    /// embedded-byte player API; file identities name the retained handle, not its pathname.
    pub fn identity(&self) -> u64 {
        match &self.storage {
            Storage::Bytes(bytes) => Arc::as_ptr(bytes) as u64,
            #[cfg(not(target_arch = "wasm32"))]
            Storage::File(file) => Arc::as_ptr(file) as u64,
        }
    }

    pub(crate) fn embedded(&self) -> Option<&Bytes> {
        match &self.storage {
            Storage::Bytes(bytes) => Some(bytes),
            #[cfg(not(target_arch = "wasm32"))]
            Storage::File(_) => None,
        }
    }

    pub(crate) fn header(&self, limit: usize) -> Result<Vec<u8>> {
        let size = self.len.min(limit as u64) as usize;
        let mut header = vec![0; size];
        self.read_at(0, &mut header).map_err(|e| MediaError::Corrupt(e.to_string()))?;
        Ok(header)
    }

    pub(crate) fn container(&self) -> Result<Container> {
        match self.embedded() {
            Some(bytes) => Ok(Container::sniff(bytes)),
            None => Ok(Container::sniff(&self.header(64 * 1024)?)),
        }
    }

    /// A separate seek cursor over this source (sharing neither file position nor buffers).
    pub(crate) fn reader(&self) -> SourceReader {
        SourceReader { source: self.clone(), position: 0 }
    }
}

impl ByteSource for Source {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        if offset.checked_add(buf.len() as u64).is_none_or(|end| end > self.len) {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "read past end of media source"));
        }
        match &self.storage {
            Storage::Bytes(bytes) => bytes.read_at(offset, buf),
            #[cfg(not(target_arch = "wasm32"))]
            Storage::File(file) => file.read_at(offset, buf),
        }
    }
}

pub(crate) struct SourceReader {
    source: Source,
    position: u64,
}

impl Read for SourceReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let remaining = self.source.len.saturating_sub(self.position);
        let count = remaining.min(buf.len() as u64) as usize;
        if count == 0 {
            return Ok(0);
        }
        self.source.read_at(self.position, &mut buf[..count])?;
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for SourceReader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let position = match from {
            SeekFrom::Start(position) => i128::from(position),
            SeekFrom::Current(delta) => i128::from(self.position) + i128::from(delta),
            SeekFrom::End(delta) => i128::from(self.source.len) + i128::from(delta),
        };
        self.position = u64::try_from(position).map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid media seek"))?;
        Ok(self.position)
    }
}

impl symphonia::core::io::MediaSource for SourceReader {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.source.len)
    }
}
