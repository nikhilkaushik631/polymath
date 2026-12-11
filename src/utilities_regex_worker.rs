//! Desktop regex isolation. A deadline terminates and reaps expensive patterns.
//! The child receives data only; it has no application window or agent endpoint.
use polymath_local_tools::{Output, Parameters};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

const REQUEST_LIMIT: usize = 1024 * 1024;
const RESPONSE_LIMIT: usize = 8 * 1024 * 1024 + 1024;
const DEADLINE: Duration = Duration::from_secs(3);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    input: String,
    parameters: Parameters,
}

struct OwnedChild(Child);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        // Always reap, including a timeout, broken pipe or malformed response.
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

fn read_bounded(reader: impl Read, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Could not read regex worker data: {error}"))?;
    if bytes.len() > limit {
        return Err("Regex worker data exceeded its size limit.".into());
    }
    Ok(bytes)
}

pub(super) fn serve() {
    let result: Result<String, String> = (|| {
        let bytes = read_bounded(std::io::stdin().lock(), REQUEST_LIMIT)?;
        let request: Request = serde_json::from_slice(&bytes)
            .map_err(|_| "Invalid regex worker request.".to_owned())?;
        polymath_local_tools::run("regex-library", &request.input, &request.parameters)
            .map(|output| output.text)
    })();
    // Never write source text or diagnostics to a log. Only the parent reads this pipe.
    if let Ok(bytes) = serde_json::to_vec(&result)
        && bytes.len() <= RESPONSE_LIMIT
    {
        let _ = std::io::stdout().lock().write_all(&bytes);
    }
}

pub(super) fn run(input: &str, parameters: &Parameters) -> Result<Output, String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("Could not locate the regex worker: {error}"))?;
    let request = Request {
        input: input.into(),
        parameters: parameters.clone(),
    };
    let bytes = serde_json::to_vec(&request).map_err(|error| error.to_string())?;
    let mut command = Command::new(executable);
    command.arg("--utility-regex-worker");
    run_command(&mut command, bytes, DEADLINE)
}

fn run_command(
    command: &mut Command,
    bytes: Vec<u8>,
    deadline: Duration,
) -> Result<Output, String> {
    if bytes.len() > REQUEST_LIMIT {
        return Err("Regex input and options exceed the worker request limit.".into());
    }
    let started = Instant::now();
    let mut child = OwnedChild(
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("Could not start the regex worker: {error}"))?,
    );
    let mut stdin = child
        .0
        .stdin
        .take()
        .ok_or("Missing regex worker input pipe.")?;
    let stdout = child
        .0
        .stdout
        .take()
        .ok_or("Missing regex worker output pipe.")?;
    let (sender, receiver) = mpsc::channel();
    let writer_sender = sender.clone();
    let writer = std::thread::Builder::new()
        .name("Regex input".into())
        .spawn(move || {
            let result = stdin
                .write_all(&bytes)
                .map_err(|error| format!("Regex input failed: {error}"));
            drop(stdin);
            if let Err(error) = result {
                let _ = writer_sender.send(Err(error));
            }
        })
        .map_err(|error| format!("Could not write regex input: {error}"))?;
    let reader = match std::thread::Builder::new()
        .name("Regex output".into())
        .spawn(move || {
            let _ = sender.send(read_bounded(stdout, RESPONSE_LIMIT));
        }) {
        Ok(reader) => reader,
        Err(error) => {
            drop(child);
            let _ = writer.join();
            return Err(format!("Could not read regex output: {error}"));
        }
    };
    let result = receiver.recv_timeout(deadline.saturating_sub(started.elapsed()))
        .map_err(|_| "Pattern exceeded the three-second execution limit. Simplify it or shorten the test text.".to_owned())
        .and_then(|result| result);
    let mut status = None;
    if result.is_ok() {
        while started.elapsed() < deadline {
            match child.0.try_wait() {
                Ok(Some(exit)) => {
                    status = Some(exit);
                    break;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(5)),
                Err(_) => break,
            }
        }
    }
    drop(child);
    let _ = writer.join();
    let _ = reader.join();
    let response = result?;
    if !status.is_some_and(|status| status.success()) {
        return Err("The regex worker stopped without a successful result.".into());
    }
    let decoded: Result<String, String> = serde_json::from_slice(&response)
        .map_err(|_| "The regex worker returned an invalid response.".to_owned())?;
    let text = decoded?;
    if text.len() > polymath_local_tools::MAX_OUTPUT_BYTES {
        return Err("The regex result exceeded its output limit.".into());
    }
    Ok(Output {
        text,
        extension: "json",
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    fn shell(script: &str, deadline: Duration) -> Result<Output, String> {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        run_command(&mut command, b"{}".to_vec(), deadline)
    }
    #[test]
    fn regex_worker_accepts_only_a_complete_successful_protocol() {
        let output = shell("cat >/dev/null; printf '%s' '{\"Ok\":\"{}\"}'", DEADLINE).unwrap();
        assert_eq!(output.text, "{}");
        assert!(shell("cat >/dev/null; printf nope", DEADLINE).is_err());
        assert!(
            shell(
                "cat >/dev/null; printf '%s' '{\"Ok\":\"{}\"}'; exit 1",
                DEADLINE
            )
            .is_err()
        );
        assert!(
            shell(
                "cat >/dev/null; printf '%s' '{\"Err\":\"Invalid pattern\"}'",
                DEADLINE
            )
            .unwrap_err()
            .contains("Invalid pattern")
        );
    }
    #[test]
    fn regex_worker_kills_a_busy_child_and_remains_usable() {
        let start = Instant::now();
        assert!(
            shell("while :; do :; done", Duration::from_millis(80))
                .unwrap_err()
                .contains("execution limit")
        );
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(shell("cat >/dev/null; printf '%s' '{\"Ok\":\"{}\"}'", DEADLINE).is_ok());
    }
    #[test]
    fn regex_worker_rejects_oversized_request_before_starting() {
        assert!(
            run_command(
                &mut Command::new("/nonexistent"),
                vec![0; REQUEST_LIMIT + 1],
                DEADLINE
            )
            .unwrap_err()
            .contains("request limit")
        );
        assert!(read_bounded(&b"12345"[..], 4).is_err());
    }
}
