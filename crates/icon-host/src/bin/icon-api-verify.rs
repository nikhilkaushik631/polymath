//! Verification-only JSONL driver. Executable paths are explicit runner arguments, not API input.
use polymath_icon_host as host;
use serde::Deserialize;
use std::{
    io::{BufRead, Write},
    path::PathBuf,
    sync::Arc,
};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    route: String,
    input: String,
}
fn run() -> Result<(), String> {
    let args = std::env::args_os().collect::<Vec<_>>();
    if args.len() != 3 {
        return Err("Usage: icon-api-verify OWNED_WORKER OWNED_TEXT_HELPER".into());
    }
    let exe = host::Executables {
        icon: PathBuf::from(&args[1]),
        text: PathBuf::from(&args[2]),
    };
    let mut stdout = std::io::stdout().lock();
    let mut reader = std::io::stdin().lock();
    let mut total = 0usize;
    let mut count = 0u64;
    loop {
        let mut raw = Vec::new();
        let mut bounded = std::io::Read::take(&mut reader, 2 * 1024 * 1024 + 1);
        let n = bounded
            .read_until(b'\n', &mut raw)
            .map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if raw.len() > 2 * 1024 * 1024 {
            return Err("Verification request line too large.".into());
        }
        total = total.checked_add(n).ok_or("Verification input overflow")?;
        if total > 16 * 1024 * 1024 || count >= 128 {
            return Err("Verification input budget exceeded.".into());
        }
        let case: Case = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
        if case.name.len() > 256 {
            return Err("Verification name too long.".into());
        }
        count += 1;
        let result = host::ComputeRequest::parse(&case.route, &case.input).and_then(|r| {
            host::compute_owned(
                host::Ticket {
                    instance: 1,
                    revision: count,
                    generation: count,
                },
                r,
                &exe,
                Arc::new(|| false),
            )
        });
        let output = match result {
            Ok(result) => serde_json::json!({"name":case.name,"ok":true,"result":result}),
            Err(e) => serde_json::json!({"name":case.name,"ok":false,"error":e}),
        };
        serde_json::to_writer(&mut stdout, &output).map_err(|e| e.to_string())?;
        stdout.write_all(b"\n").map_err(|e| e.to_string())?;
        stdout.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
