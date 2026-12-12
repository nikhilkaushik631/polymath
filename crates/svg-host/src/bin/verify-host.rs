//! Verification only: synthetic JSONL in, bounded non-source receipts out.
//! This binary also hosts its own isolated child dispatch; no app or GUI starts.
use polymath_svg_host::{
    Cancellation, Metrics, PreparedJob, Ticket, WORKER_FLAG, run_owned_observed,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{self, BufRead, Read, Write},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
const MAX_LINE: usize = 8 * 1024 * 1024;
const PREFIX: usize = 64 * 1024;
const MAX_PREFIX: usize = 1024 * 1024;
const TOTAL: Duration = Duration::from_secs(180);
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    name: String,
    input: String,
    #[serde(default = "route")]
    route: String,
    #[serde(default)]
    options: svg_core::Options,
    #[serde(default = "operation")]
    operation: String,
    #[serde(default = "edge")]
    preview_edge: u32,
    expected_svg_sha256: Option<String>,
    cancel_after_ms: Option<u64>,
    #[serde(default = "yes")]
    include_output: bool,
    #[serde(default = "prefix_limit")]
    capture_limit_bytes: usize,
}
fn route() -> String {
    "svg-tools".into()
}
fn operation() -> String {
    "prepare".into()
}
fn edge() -> u32 {
    640
}
fn prefix_limit() -> usize {
    PREFIX
}
fn yes() -> bool {
    true
}
struct Capture {
    count: u64,
    digest: Sha256,
    prefix: Vec<u8>,
    limit: usize,
}
#[derive(Clone)]
struct Sink(Arc<Mutex<Capture>>);
impl Sink {
    fn new() -> Self {
        Self::with_limit(PREFIX)
    }
    fn with_limit(limit: usize) -> Self {
        Self(Arc::new(Mutex::new(Capture {
            count: 0,
            digest: Sha256::new(),
            prefix: Vec::new(),
            limit,
        })))
    }
    fn receipt(&self, include: bool, complete: bool) -> Value {
        match self.0.lock() {
            Ok(v) => {
                let prefix_hex = if include {
                    Some(
                        v.prefix
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<String>(),
                    )
                } else {
                    None
                };
                json!({"bytes":v.count,"sha256":format!("{:x}",v.digest.clone().finalize()),"prefixHex":prefix_hex,"completePrefix":v.count==v.prefix.len()as u64,"complete":complete})
            }
            Err(_) => json!({"error":"verification capture unavailable"}),
        }
    }
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let mut v = self
            .0
            .lock()
            .map_err(|_| io::Error::other("capture lock"))?;
        let count = v
            .count
            .checked_add(b.len() as u64)
            .ok_or_else(|| io::Error::other("capture bound"))?;
        if count > 80 * 1024 * 1024 {
            return Err(io::Error::other("capture bound"));
        }
        v.count = count;
        v.digest.update(b);
        let n = (v.limit - v.prefix.len()).min(b.len());
        v.prefix.extend_from_slice(&b[..n]);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
struct Owned(Child);
impl Drop for Owned {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
fn pid_gone(pid: u32) -> Option<bool> {
    let mut probe = Owned(
        Command::new("/bin/ps")
            .args(["-o", "pid=", "-p", &pid.to_string()])
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?,
    );
    let end = Instant::now() + Duration::from_millis(250);
    let status = loop {
        if Instant::now() >= end {
            return None;
        }
        match probe.0.try_wait().ok()? {
            Some(s) => break s,
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    };
    let mut out = Vec::new();
    probe
        .0
        .stdout
        .take()?
        .take(129)
        .read_to_end(&mut out)
        .ok()?;
    if out.len() > 128 {
        return None;
    }
    let text = std::str::from_utf8(&out).ok()?.trim();
    if status.code() == Some(1) && text.is_empty() {
        Some(true)
    } else if status.success() && text.parse::<u32>().ok() == Some(pid) {
        Some(false)
    } else {
        None
    }
}
fn cleanup(metrics: Option<(Metrics, Option<String>)>) -> Value {
    match metrics {
        None => Value::Null,
        Some((m, class)) => {
            json!({"childPid":m.child_pid,"childReaped":m.child_reaped,"pidGone":pid_gone(m.child_pid),"peakSampledRss":m.peak_sampled_rss,"memorySamples":m.memory_samples,"elapsedMs":m.elapsed.as_millis(),"terminalClass":class})
        }
    }
}
fn execute(request: Request, index: u64, overall: Instant) -> Value {
    let name = request.name;
    if name.len() > 128
        || request.cancel_after_ms.is_some_and(|ms| ms > 60_000)
        || request.capture_limit_bytes == 0
        || request.capture_limit_bytes > MAX_PREFIX
    {
        return json!({"name":name.chars().take(128).collect::<String>(),"ok":false,"error":{"class":"verification-request","message":"Name, cancellation delay or capture limit exceeds the verification bound."}});
    }
    let job_started = Instant::now();
    let cancellation_requested = Arc::new(AtomicBool::new(false));
    let cancelled = Arc::clone(&cancellation_requested);
    let delay = request.cancel_after_ms.map(Duration::from_millis);
    let cancel: Cancellation = Arc::new(move || {
        let yes = overall.elapsed() >= TOTAL || delay.is_some_and(|d| job_started.elapsed() >= d);
        if yes {
            cancelled.store(true, Ordering::Release);
        }
        yes
    });
    let ticket = Ticket {
        instance: 1,
        revision: index,
        generation: index,
    };
    let job = match request.operation.as_str() {
        "prepare" => PreparedJob::from_explicit_update(
            ticket,
            &request.route,
            request.input,
            request.options,
            request.preview_edge,
        ),
        "png" => PreparedJob::from_explicit_png_save(
            ticket,
            &request.route,
            request.input,
            request.options,
            request.expected_svg_sha256.unwrap_or_default(),
        ),
        _ => Err(svg_core::Error::new(
            "verification-request",
            "Operation must be prepare or png.",
        )),
    };
    let sink = Sink::with_limit(request.capture_limit_bytes);
    let mut observed = None;
    let result = job.and_then(|job| {
        let exe = std::env::current_exe().map_err(|_| {
            svg_core::Error::new(
                "worker",
                "Could not locate the owned verification executable.",
            )
        })?;
        run_owned_observed(job, &exe, sink.clone(), cancel, &mut |m, c| {
            observed = Some((m.clone(), c.map(str::to_owned)))
        })
    });
    let cleanup = cleanup(observed);
    let cancelled = cancellation_requested.load(Ordering::Acquire);
    let total_expired = overall.elapsed() >= TOTAL;
    match result {
        Ok(completion) => {
            let m = completion.response.metadata;
            json!({"name":name,"ok":true,"metadata":{"ticket":m.ticket,"bodyKind":m.body_kind,"bodyWidth":m.body_width,"bodyHeight":m.body_height,"svgSha256":m.svg_sha256,"dimensions":m.dimensions,"inspection":m.inspection,"diagnostics":m.diagnostics},"output":sink.receipt(request.include_output,true),"cleanup":cleanup,"cancelRequested":cancelled,"overallDeadlineReached":total_expired})
        }
        Err(error) => {
            json!({"name":name,"ok":false,"error":error,"output":sink.receipt(request.include_output,false),"cleanup":cleanup,"cancelRequested":cancelled,"overallDeadlineReached":total_expired})
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() == 2 && args[1] == WORKER_FLAG {
        return polymath_svg_host::serve(io::stdin().lock(), io::stdout().lock())
            .map_err(Into::into);
    }
    if args.len() != 1 {
        return Err("verification driver accepts stdin JSONL only".into());
    }
    let started = Instant::now();
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    for index in 1..=128u64 {
        if started.elapsed() >= TOTAL {
            break;
        }
        let mut bytes = Vec::new();
        let count = (&mut input)
            .take((MAX_LINE + 1) as u64)
            .read_until(b'\n', &mut bytes)?;
        if count == 0 {
            return Ok(());
        }
        if bytes.len() > MAX_LINE {
            return Err("verification request line exceeds 8 MiB".into());
        }
        let request: Request = match serde_json::from_slice(&bytes) {
            Ok(r) => r,
            Err(_) => {
                serde_json::to_writer(
                    &mut output,
                    &json!({"name":"invalid-request","ok":false,"error":{"class":"verification-request","message":"Malformed or unknown verification fields."}}),
                )?;
                writeln!(output)?;
                output.flush()?;
                continue;
            }
        };
        let response = execute(request, index, started);
        serde_json::to_writer(&mut output, &response)?;
        writeln!(output)?;
        output.flush()?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_outputs_keep_only_bounded_prefix() {
        let mut sink = Sink::new();
        let block = vec![3; 65536];
        for _ in 0..20 {
            sink.write_all(&block).unwrap();
        }
        let receipt = sink.receipt(true, true);
        assert_eq!(receipt["bytes"], 1310720);
        assert_eq!(receipt["prefixHex"].as_str().unwrap().len(), PREFIX * 2);
        assert_eq!(receipt["completePrefix"], false);
    }
    #[test]
    fn explicit_prefix_omission_never_exposes_pixels() {
        let mut sink = Sink::new();
        sink.write_all(&[10, 20, 30, 255]).unwrap();
        let receipt = sink.receipt(false, true);
        assert!(receipt["prefixHex"].is_null());
        assert_eq!(receipt["completePrefix"], true);
    }
    #[test]
    fn capture_limit_is_bounded_and_cannot_launch_when_invalid() {
        let mut sink = Sink::with_limit(MAX_PREFIX);
        let block = vec![5; 65536];
        for _ in 0..17 {
            sink.write_all(&block).unwrap();
        }
        assert_eq!(
            sink.receipt(true, true)["prefixHex"]
                .as_str()
                .unwrap()
                .len(),
            MAX_PREFIX * 2
        );
        for cap in [0, MAX_PREFIX + 1] {
            let request: Request = serde_json::from_value(
                json!({"name":"bad-capture","input":"<svg/>","captureLimitBytes":cap}),
            )
            .unwrap();
            let report = execute(request, 1, Instant::now());
            assert_eq!(report["error"]["class"], "verification-request");
            assert!(report.get("cleanup").is_none() || report["cleanup"].is_null());
        }
    }
    #[test]
    fn invalid_operation_never_launches_a_child() {
        let value: Request = serde_json::from_value(
            json!({"name":"invalid","input":"<svg/>","operation":"network"}),
        )
        .unwrap();
        let report = execute(value, 1, Instant::now());
        assert_eq!(report["error"]["class"], "verification-request");
        assert!(report["cleanup"].is_null());
    }
}
