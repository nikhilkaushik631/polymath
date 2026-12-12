//! Native file-tool core. No filesystem paths are opened here.
//! Callers own file authorization, stable-handle validation and staged publication.
use serde::Serialize;
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use zip_bounded as zip;

pub mod archive;
#[cfg(test)]
mod fixture_adapter;
pub mod hex;
pub mod inline;
pub use inline::run_inline;
pub mod metadata;
pub mod streams;
#[cfg(test)]
mod test_allocation_guard;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_zip_limits;

pub const BUFFER_BYTES: usize = 64 * 1024;
pub const MAX_ENTRIES: usize = 100_000;
pub const MAX_METADATA_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_WINDOW_BYTES: usize = 64 * 1024;
pub const MAX_PATTERN_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Error {
    pub class: String,
    pub message: String,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
pub fn error(class: &str, message: impl Into<String>) -> Error {
    Error {
        class: class.into(),
        message: message.into(),
    }
}
pub fn io_error(e: io::Error) -> Error {
    error("io", e.to_string())
}
pub fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b)
        .ok_or_else(|| error("size-overflow", "The byte total exceeds u64."))
}
/// Host provides cooperative cancellation and coalesced progress. Neither callback
/// may execute file contents, open another input or silently ignore cancellation.
pub trait Control {
    fn check(&mut self) -> Result<()>;
    fn progress(&mut self, processed: u64, total: Option<u64>);
}
pub struct Uninterrupted;
impl Control for Uninterrupted {
    fn check(&mut self) -> Result<()> {
        Ok(())
    }
    fn progress(&mut self, _: u64, _: Option<u64>) {}
}
pub fn read_some(
    reader: &mut impl Read,
    buffer: &mut [u8],
    control: &mut impl Control,
) -> Result<usize> {
    loop {
        control.check()?;
        match reader.read(buffer) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            value => return value.map_err(io_error),
        }
    }
}
pub fn read_filled(
    reader: &mut impl Read,
    buffer: &mut [u8],
    control: &mut impl Control,
) -> Result<usize> {
    let mut used = 0;
    while used < buffer.len() {
        let count = read_some(reader, &mut buffer[used..], control)?;
        if count == 0 {
            break;
        }
        used += count;
    }
    Ok(used)
}
/// Read precisely the observed size and verify EOF. No endlessly growing input.
pub fn stream_exact(
    reader: &mut impl Read,
    expected: u64,
    control: &mut impl Control,
    mut consume: impl FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let mut buffer = vec![0; BUFFER_BYTES];
    let mut done = 0;
    while done < expected {
        let wanted = (expected - done).min(BUFFER_BYTES as u64) as usize;
        let count = read_some(reader, &mut buffer[..wanted], control)?;
        if count == 0 {
            return Err(error(
                "changed-input",
                "Input ended before its observed size.",
            ));
        }
        consume(&buffer[..count])?;
        done = add(done, count as u64)?;
        control.progress(done, Some(expected));
    }
    if read_some(reader, &mut buffer[..1], control)? != 0 {
        return Err(error(
            "changed-input",
            "Input grew beyond its observed size.",
        ));
    }
    control.progress(done, Some(expected));
    Ok(())
}

/// Share with the host's worker/job cancellation state. File inputs used by ZIP
/// parsing or decoding must be wrapped, so cancellation is checked inside a
/// library read that may consume compressed bytes without producing output.
#[derive(Clone, Default)]
pub struct CancelFlag(Arc<AtomicBool>);
impl CancelFlag {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(error("cancelled", "Operation cancelled."))
        } else {
            Ok(())
        }
    }
}
pub struct CancelReader<R> {
    inner: R,
    cancelled: Arc<dyn Fn() -> bool + Send + Sync>,
}
impl<R> CancelReader<R> {
    pub fn new(inner: R, cancel: CancelFlag) -> Self {
        Self::with_cancel(inner, move || cancel.is_cancelled())
    }
    /// Query the host's single cancel/commit gate directly, rather than mirror
    /// cancellation into another flag with a propagation race.
    pub fn with_cancel(inner: R, cancelled: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self {
            inner,
            cancelled: Arc::new(cancelled),
        }
    }
    pub fn into_inner(self) -> R {
        self.inner
    }
    fn check(&self) -> io::Result<()> {
        if (self.cancelled)() {
            Err(io::Error::other(error("cancelled", "Operation cancelled.")))
        } else {
            Ok(())
        }
    }
}
impl<R: Read> Read for CancelReader<R> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.check()?;
        self.inner.read(bytes)
    }
}
impl<R: Seek> Seek for CancelReader<R> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.check()?;
        self.inner.seek(from)
    }
}
