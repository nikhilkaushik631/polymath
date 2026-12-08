//! Clipboard writes for utility results that can contain credentials or plaintext.
//!
//! Call from the utility worker: Android's Activity request can block. The caller
//! must not also enqueue egui's normal copy command, which would replace these
//! platform-specific privacy flags with an ordinary clipboard item.

pub(super) fn copy_sensitive(text: String) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        polymath_android_platform::request(
            "clipboard.set",
            serde_json::json!({ "text": text, "sensitive": true }),
        )?;
        Ok(())
    }

    #[cfg(not(target_os = "android"))]
    {
        let mut clipboard = arboard::Clipboard::new().map_err(|error| error.to_string())?;

        #[cfg(target_os = "macos")]
        {
            use arboard::SetExtApple;
            clipboard
                .set()
                .exclude_from_history()
                .text(text)
                .map_err(|error| error.to_string())
        }

        #[cfg(target_os = "windows")]
        {
            use arboard::SetExtWindows;
            clipboard
                .set()
                .exclude_from_history()
                .exclude_from_cloud()
                .text(text)
                .map_err(|error| error.to_string())
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            // arboard exposes no portable history-exclusion metadata here.
            // Clipboard managers may retain this text. On Linux, persistence
            // also depends on another clipboard owner retaining the selection.
            clipboard.set_text(text).map_err(|error| error.to_string())
        }
    }
}
