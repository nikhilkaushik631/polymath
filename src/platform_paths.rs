//! Platform-owned app data. Never put preferences beside a user's documents.
use std::path::PathBuf;

pub(crate) fn data_dir() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("POLYMATH_DATA_DIR") {
        return Some(PathBuf::from(path));
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Polymath"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(|p| PathBuf::from(p).join("Library/Application Support/Polymath"))
    }
    #[cfg(target_os = "android")]
    {
        polymath_android_platform::files_dir()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
            .map(|p| p.join("polymath"))
    }
}
