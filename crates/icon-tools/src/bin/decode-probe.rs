//! Bounded synthetic-fixture decoder probe; never a native input capability.
use base64::{Engine, engine::general_purpose::STANDARD};
use std::io::{BufRead, Write};
fn main() {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for _ in 0..128 {
        let mut line = Vec::new();
        match std::io::Read::take(&mut input, 2 * 1024 * 1024 + 1).read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) if line.len() <= 2 * 1024 * 1024 => {}
            _ => std::process::exit(2),
        }
        let request: serde_json::Value = match serde_json::from_slice(&line) {
            Ok(v) => v,
            Err(_) => std::process::exit(2),
        };
        let name = request.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name.len() > 128 {
            std::process::exit(2);
        }
        let answer = match request
            .get("inputBase64")
            .and_then(|v| v.as_str())
            .and_then(|v| STANDARD.decode(v).ok())
        {
            Some(bytes) => match polymath_icon_tools::decode_image(&bytes, &|| false) {
                Ok(v) if v.raster.rgba.len() <= 256 * 1024 => {
                    serde_json::json!({"name":name,"ok":true,"width":v.raster.width,"height":v.raster.height,"format":v.format,"notes":v.notes,"rgba":v.raster.rgba})
                }
                Ok(_) => {
                    serde_json::json!({"name":name,"ok":false,"error":{"class":"verification-output-limit","message":"Synthetic probe pixel output exceeds its bound."}})
                }
                Err(e) => serde_json::json!({"name":name,"ok":false,"error":e}),
            },
            None => {
                serde_json::json!({"name":name,"ok":false,"error":{"class":"request","message":"Invalid fixture encoding."}})
            }
        };
        if writeln!(out, "{answer}").is_err() || out.flush().is_err() {
            std::process::exit(1);
        }
    }
}
