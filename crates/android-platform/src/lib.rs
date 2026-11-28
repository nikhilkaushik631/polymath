//! Private, bounded requests to the Android Activity. No sockets or JNI pointer access.
#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

static FILES: OnceLock<PathBuf> = OnceLock::new();
static NEXT: AtomicU64 = AtomicU64::new(1);

pub fn initialize(files: PathBuf) -> Result<(), String> {
    let requests = files.join("platform-requests");
    fs::create_dir_all(&requests).map_err(|e| e.to_string())?;
    if FILES.get().is_none() {
        // Replies from a terminated process must never satisfy a later request after PID reuse.
        for entry in fs::read_dir(&requests)
            .map_err(|e| e.to_string())?
            .flatten()
            .take(2000)
        {
            let path = entry.path();
            if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("request" | "reply" | "tmp")
            ) {
                let _ = fs::remove_file(path);
            }
        }
    }
    match FILES.set(files.clone()) {
        Ok(()) => Ok(()),
        Err(_) if FILES.get() == Some(&files) => Ok(()),
        Err(_) => Err("Android storage changed while the app was running".into()),
    }
}

pub fn files_dir() -> Option<PathBuf> {
    FILES.get().cloned()
}

pub fn request(operation: &str, arguments: Value) -> Result<Value, String> {
    let root = FILES
        .get()
        .ok_or("Android host is not ready")?
        .join("platform-requests");
    let id = format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let request = root.join(format!("{id}.request"));
    let reply = root.join(format!("{id}.reply"));
    let temporary = root.join(format!("{id}.tmp"));
    let data = serde_json::to_vec(&json!({"operation":operation, "arguments":arguments}))
        .map_err(|e| e.to_string())?;
    if data.len() > 4 * 1024 * 1024 {
        return Err("This Android request is too large".into());
    }
    fs::write(&temporary, data)
        .and_then(|()| fs::rename(&temporary, &request))
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    let result = loop {
        match read_reply(&reply) {
            Ok(Some(value)) => break value,
            Ok(None) if start.elapsed() < Duration::from_secs(300) => {
                std::thread::sleep(Duration::from_millis(40))
            }
            Ok(None) => {
                break Err("Android did not answer. Reopen the file picker and try again.".into());
            }
            Err(error) => break Err(error.to_string()),
        }
    };
    let _ = fs::remove_file(request);
    let _ = fs::remove_file(reply);
    let _ = fs::remove_file(temporary);
    result
}

fn read_reply(path: &Path) -> io::Result<Option<Result<Value, String>>> {
    let metadata = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if metadata.len() > 4 * 1024 * 1024 {
        return Err(io::Error::other("Android reply exceeded its limit"));
    }
    let value: Value = serde_json::from_slice(&fs::read(path)?).map_err(io::Error::other)?;
    Ok(Some(
        if let Some(error) = value.get("error").and_then(Value::as_str) {
            Err(error.to_owned())
        } else {
            Ok(value.get("result").cloned().unwrap_or(Value::Null))
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_reply_reports_cancellation_errors_and_oversize_without_panicking() {
        let root = std::env::temp_dir().join(format!(
            "polymath-android-reply-test-{}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("reply.json");
        assert!(read_reply(&path).unwrap().is_none());
        fs::write(&path, br#"{"result":null}"#).unwrap();
        assert_eq!(read_reply(&path).unwrap(), Some(Ok(Value::Null)));
        fs::write(&path, br#"{"error":"Destination is full"}"#).unwrap();
        assert_eq!(
            read_reply(&path).unwrap(),
            Some(Err("Destination is full".into()))
        );
        fs::write(&path, b"not JSON").unwrap();
        assert!(read_reply(&path).is_err());
        fs::File::create(&path)
            .unwrap()
            .set_len(4 * 1024 * 1024 + 1)
            .unwrap();
        assert!(read_reply(&path).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
