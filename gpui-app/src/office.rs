//! Office previews reuse the existing engines with a bounded input snapshot.
//! They never open an editable UI session or write to the source document.
use base64::Engine as _;
use std::path::Path;

pub fn pdf_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("The filename is not valid UTF-8")?;
    let bytes = crate::pdf::read_bounded(path, crate::pdf::MAX_PDF_BYTES)?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let pdf = match ext.as_str() {
        "docx" | "docm" | "dotx" | "dotm" | "doc" | "dot" | "odt" | "rtf" => {
            let document = wordcraft_engine::io::open_bytes(name, &bytes)?;
            wordcraft_engine::io::save_bytes("preview.pdf", &document)?
        }
        "xlsx" | "xlsm" | "xltx" | "xltm" | "xlsb" | "ods" | "csv" | "tsv" => {
            let mut session = gridcraft_engine::Session::new();
            session.execute("file.open", serde_json::json!({ "name": name, "base64": base64::engine::general_purpose::STANDARD.encode(&bytes) })).map_err(|e| e.to_string())?;
            let count = session.active().map_or(0, |doc| doc.wb.sheets.len());
            for sheet in 0..count {
                session
                    .execute(
                        "pageLayout.pageSetup",
                        serde_json::json!({ "sheet": sheet, "gridlines": true, "headings": true }),
                    )
                    .map_err(|e| e.to_string())?;
            }
            let result = session
                .execute("file.exportPdf", serde_json::json!({"sheets":"all"}))
                .map_err(|e| e.to_string())?;
            let encoded = result["base64"]
                .as_str()
                .ok_or("The spreadsheet exporter returned no PDF")?;
            base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .map_err(|e| e.to_string())?
        }
        "pptx" | "potx" | "ppsx" | "deckcraft" => {
            let presentation = deckcraft_engine::cmd::file::open_presentation(name, &bytes)
                .map_err(|e| e.to_string())?;
            deckcraft_engine::cmd::file::save_bytes(&presentation, "pdf")
                .map_err(|e| e.to_string())?
        }
        _ => return Err(format!("Reader has no office preview for .{ext}")),
    };
    if pdf.len() as u64 > crate::pdf::MAX_PDF_BYTES {
        return Err("The generated office preview exceeds the 128 MB PDF limit".into());
    }
    Ok(pdf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_and_workbook_previews_leave_original_bytes_unchanged() {
        let folder = std::env::temp_dir().join(format!(
            "polymath-gpui-office-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&folder).unwrap();
        let word = wordcraft_engine::io::open_bytes(
            "fixture.txt",
            b"Office preview preserves the source.",
        )
        .unwrap();
        let docx = wordcraft_engine::io::save_bytes("fixture.docx", &word).unwrap();
        for (name, bytes) in [
            ("fixture.docx", docx),
            (
                "fixture.csv",
                b"Product,Count\nApples,12\nPears,7\n".to_vec(),
            ),
        ] {
            let path = folder.join(name);
            std::fs::write(&path, &bytes).unwrap();
            let pdf = pdf_bytes(&path).unwrap();
            assert!(pdf.starts_with(b"%PDF-"));
            let document = crate::pdf::PdfDocument::from_bytes("preview.pdf", pdf, None).unwrap();
            assert!(!document.info().pages.is_empty());
            assert_eq!(std::fs::read(path).unwrap(), bytes);
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
