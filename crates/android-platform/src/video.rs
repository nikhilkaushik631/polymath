//! Worker-only requests to Android's local media codecs and in-app player.
use crate::{files_dir, request};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub fn probe(path: &Path) -> Result<Value, String> {
    request("video.probe", json!({"path": path}))
}

pub fn thumbnail(path: &Path, seconds: f64, max_width: u32) -> Result<Vec<u8>, String> {
    let reply = request(
        "video.thumbnail",
        json!({"path": path, "seconds": seconds, "maxWidth": max_width}),
    )?;
    let path = reply["path"]
        .as_str()
        .ok_or("Android returned no preview frame")?;
    let path = Path::new(path).canonicalize().map_err(|e| e.to_string())?;
    let files = files_dir().ok_or("Android storage is unavailable")?;
    let frames = files
        .parent()
        .ok_or("Android cache is unavailable")?
        .join("cache/video-frames")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !path.starts_with(frames) || !path.is_file() {
        return Err("Android preview is outside its private cache".into());
    }
    let result = if fs::metadata(&path).is_ok_and(|m| m.len() <= 8 * 1024 * 1024) {
        fs::read(&path).map_err(|e| e.to_string())
    } else {
        Err("Android preview frame is too large".into())
    };
    let _ = fs::remove_file(path);
    result
}

pub fn preview(clips: Value, mute: bool) -> Result<(), String> {
    request("video.play", json!({"clips": clips, "mute": mute})).map(|_| ())
}

pub fn begin_export(arguments: Value) -> Result<(), String> {
    request("video.export", arguments).map(|_| ())
}
