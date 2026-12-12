//! Synthetic JSONL fixture runner; never accepts filesystem paths or loads external resources.
use base64::Engine;
use polymath_svg_tools::{Options, prepare};
use std::io::{self, BufRead, Read, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    loop {
        let mut line = Vec::new();
        let count = reader
            .by_ref()
            .take(2 * 1024 * 1024 + 1)
            .read_until(b'\n', &mut line)?;
        if count == 0 {
            break;
        }
        if line.len() > 2 * 1024 * 1024 {
            return Err("fixture request exceeds 2 MiB".into());
        }
        let request: serde_json::Value = serde_json::from_slice(&line)?;
        let name = request
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("unnamed");
        let route = request
            .get("route")
            .and_then(|v| v.as_str())
            .unwrap_or("svg-tools");
        let source = request.get("input").and_then(|v| v.as_str()).unwrap_or("");
        let result = Options::parse(request.get("options").unwrap_or(&serde_json::json!({})))
            .and_then(|options| prepare(route, source, &options, &|| false));
        let response = match result {
            Ok(p) => {
                let png = if request
                    .get("renderPng")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
                {
                    let mut data = Vec::new();
                    match p.encode_png(&mut data, &|| false) {
                        Ok(()) => Some(base64::engine::general_purpose::STANDARD.encode(data)),
                        Err(e) => {
                            serde_json::to_writer(
                                &mut writer,
                                &serde_json::json!({"name":name,"ok":false,"error":e}),
                            )?;
                            writeln!(writer)?;
                            continue;
                        }
                    }
                } else {
                    None
                };
                serde_json::json!({"name":name,"ok":true,"svg":p.optimized_svg,"dimensions":p.dimensions,"inspection":p.inspection,"diagnostics":p.diagnostics,"pngBase64":png})
            }
            Err(error) => serde_json::json!({"name":name,"ok":false,"error":error}),
        };
        serde_json::to_writer(&mut writer, &response)?;
        writeln!(writer)?;
    }
    Ok(())
}
