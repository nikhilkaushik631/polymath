//! Local-only replacement for upstream's checkpoint resolver.
use anyhow::{Context, Result, ensure};
use std::path::PathBuf;

pub fn download_if_necessary(path: &str) -> Result<PathBuf> {
    ensure!(
        !path.contains("://"),
        "Pocket assets must already be installed locally"
    );
    let path = PathBuf::from(path)
        .canonicalize()
        .context("Pocket asset unavailable")?;
    ensure!(path.is_file(), "Pocket asset is not a file");
    Ok(path)
}
