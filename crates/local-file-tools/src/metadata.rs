//! Metadata-only aggregation. Content is never read to classify a file.
use super::*;
use std::collections::BTreeMap;

pub mod decimal {
    use serde::Serializer;
    pub fn serialize<S: Serializer>(v: &u64, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&v.to_string())
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub path: String,
    #[serde(serialize_with = "decimal::serialize")]
    pub size: u64,
    pub mime: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Group {
    pub name: String,
    #[serde(serialize_with = "decimal::serialize")]
    pub bytes: u64,
    pub count: u64,
    pub share: String,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    #[serde(serialize_with = "decimal::serialize")]
    pub total_bytes: u64,
    pub file_count: usize,
    pub largest: Option<String>,
    pub largest_files: Vec<Entry>,
    pub folders: Vec<Group>,
    pub types: Vec<Group>,
    pub display_share: String,
    pub largest_list_truncated: bool,
}
pub fn share(bytes: u64, total: u64) -> String {
    if total == 0 {
        return "0.0%".into();
    }
    let tenths = (bytes as u128 * 1000 + total as u128 / 2) / total as u128;
    format!("{}.{:01}%", tenths / 10, tenths % 10)
}
pub fn classify(path: &str, mime: &str) -> &'static str {
    let mime = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let ext = path
        .rsplit('/')
        .next()
        .unwrap_or(path)
        .rsplit_once('.')
        .map(|(_, v)| v.to_ascii_lowercase())
        .unwrap_or_default();
    if mime.starts_with("image/")
        || [
            "jpg", "jpeg", "png", "gif", "webp", "avif", "heic", "heif", "bmp", "tif", "tiff",
            "svg", "ico", "jxl",
        ]
        .contains(&ext.as_str())
    {
        return "Images";
    }
    if mime.starts_with("video/")
        || [
            "mp4", "mkv", "mov", "webm", "avi", "m4v", "mpeg", "mpg", "3gp",
        ]
        .contains(&ext.as_str())
    {
        return "Video";
    }
    if mime.starts_with("audio/")
        || [
            "mp3", "wav", "flac", "aac", "m4a", "ogg", "opus", "aiff", "aif", "wma",
        ]
        .contains(&ext.as_str())
    {
        return "Audio";
    }
    if mime == "application/pdf" || ext == "pdf" {
        return "PDF";
    }
    if ["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "zst", "tgz"].contains(&ext.as_str()) {
        return "Archives";
    }
    if [
        "doc", "docx", "odt", "rtf", "xls", "xlsx", "ods", "ppt", "pptx", "odp", "pages",
        "numbers", "key", "epub",
    ]
    .contains(&ext.as_str())
    {
        return "Documents";
    }
    if [
        "rs", "js", "jsx", "ts", "tsx", "html", "htm", "css", "scss", "py", "go", "c", "h", "cpp",
        "hpp", "java", "kt", "swift", "rb", "php", "sh", "sql", "vue", "svelte",
    ]
    .contains(&ext.as_str())
    {
        return "Code";
    }
    if [
        "json", "jsonl", "csv", "tsv", "xml", "yaml", "yml", "toml", "ini", "db", "sqlite",
        "parquet",
    ]
    .contains(&ext.as_str())
    {
        return "Data";
    }
    if ["txt", "md", "markdown", "log", "rst", "tex"].contains(&ext.as_str())
        || mime == "text/plain"
    {
        return "Text";
    }
    if ["ttf", "otf", "woff", "woff2", "eot"].contains(&ext.as_str()) || mime.starts_with("font/") {
        return "Fonts";
    }
    "Other"
}
fn folder(path: &str) -> String {
    let mut components = path.split('/').peekable();
    let mut kept = Vec::with_capacity(2);
    while let Some(c) = components.next() {
        if components.peek().is_none() || kept.len() == 2 {
            break;
        }
        kept.push(c);
    }
    if kept.is_empty() {
        "(top level)".into()
    } else {
        kept.join("/")
    }
}
fn group_add(map: &mut BTreeMap<String, (u64, u64)>, name: String, size: u64) -> Result<()> {
    let row = map.entry(name).or_default();
    row.0 = add(row.0, size)?;
    row.1 = add(row.1, 1)?;
    Ok(())
}
fn groups(map: BTreeMap<String, (u64, u64)>, total: u64) -> Vec<Group> {
    let mut rows: Vec<_> = map
        .into_iter()
        .map(|(name, (bytes, count))| Group {
            name,
            bytes,
            count,
            share: share(bytes, total),
        })
        .collect();
    rows.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    rows
}
pub fn summarize(
    entries: impl IntoIterator<Item = Entry>,
    control: &mut impl Control,
) -> Result<Summary> {
    let (mut total, mut budget) = (0u64, 0usize);
    let mut rows = Vec::new();
    let (mut folders, mut types) = (BTreeMap::new(), BTreeMap::new());
    for entry in entries {
        control.check()?;
        if rows.len() >= MAX_ENTRIES {
            return Err(error(
                "resource-limit",
                "Metadata reports support at most 100,000 entries.",
            ));
        }
        if entry.path.is_empty()
            || entry.path.len() > 4096
            || entry.mime.len() > 256
            || entry.path.contains('\0')
        {
            return Err(error(
                "invalid-metadata",
                "Metadata needs a nonempty path up to 4 KiB and MIME up to 256 bytes.",
            ));
        }
        // Account conservatively for entry, retained groups and report strings.
        budget = budget
            .checked_add(256 + entry.path.len() * 4 + entry.mime.len())
            .ok_or_else(|| error("resource-limit", "Metadata budget overflow."))?;
        if budget > MAX_METADATA_BYTES {
            return Err(error(
                "resource-limit",
                "Metadata report exceeds its 32 MiB budget.",
            ));
        }
        total = add(total, entry.size)?;
        group_add(&mut folders, folder(&entry.path), entry.size)?;
        group_add(
            &mut types,
            classify(&entry.path, &entry.mime).into(),
            entry.size,
        )?;
        rows.push(entry);
        control.progress(rows.len() as u64, None);
    }
    rows.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
    let count = rows.len();
    let largest = rows.first().map(|e| e.path.clone());
    let display_share = share(rows.first().map_or(0, |e| e.size), total);
    rows.truncate(200);
    Ok(Summary {
        total_bytes: total,
        file_count: count,
        largest,
        largest_files: rows,
        folders: groups(folders, total),
        types: groups(types, total),
        display_share,
        largest_list_truncated: count > 200,
    })
}
