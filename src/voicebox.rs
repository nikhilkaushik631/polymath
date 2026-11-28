//! Polymath-managed local Voicebox engine, started only when voice tools are used.
use serde::Deserialize;
use serde_json::{Value, json};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
#[cfg(not(test))]
use std::{
    fs,
    net::{TcpListener, TcpStream},
    process::{Child, Stdio},
    sync::{Mutex, OnceLock},
};
use std::{
    fs::OpenOptions,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};

#[cfg(not(test))]
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

#[cfg(not(test))]
struct ManagedServer {
    child: Child,
    url: String,
    runtime_dir: PathBuf,
    model_dir: PathBuf,
}

#[cfg(not(test))]
fn cleanup_stale_runtime(root: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == std::process::id() || !path.is_dir() {
            continue;
        }
        let still_running = Command::new("/bin/ps")
            .args(["-p", &pid.to_string(), "-o", "comm="])
            .output()
            .ok()
            .is_some_and(|output| output.status.success() && !output.stdout.is_empty());
        if !still_running {
            let _ = fs::remove_dir_all(path);
        }
    }
}

#[cfg(not(test))]
fn managed_server() -> &'static Mutex<Option<ManagedServer>> {
    static SERVER: OnceLock<Mutex<Option<ManagedServer>>> = OnceLock::new();
    SERVER.get_or_init(|| Mutex::new(None))
}

#[cfg(not(test))]
fn ensure_server() -> Result<String, String> {
    ensure_server_for(None)
}

#[cfg(not(test))]
fn ensure_server_for(requested_models: Option<&Path>) -> Result<String, String> {
    let mut state = managed_server()
        .lock()
        .map_err(|_| "The local voice engine is unavailable.".to_owned())?;
    if let Some(server) = state.as_mut() {
        if server
            .child
            .try_wait()
            .map_err(|e| e.to_string())?
            .is_none()
        {
            if requested_models.is_some_and(|path| path != server.model_dir) {
                if let Some(server) = state.take() {
                    stop_server(server);
                }
            } else {
                return Ok(server.url.clone());
            }
        }
        *state = None;
    }
    let executable = std::env::current_exe()
        .map_err(|e| format!("Could not locate Polymath: {e}"))?
        .parent()
        .ok_or("Could not locate the Polymath app bundle")?
        .join("PolymathVoicebox");
    if !executable.is_file() {
        return Err("The local voice engine is missing. Install the latest Polymath app.".into());
    }
    let data = crate::platform_paths::data_dir()
        .ok_or("Could not locate application storage")?
        .join("Voicebox");
    fs::create_dir_all(&data).map_err(|e| format!("Could not prepare voice storage: {e}"))?;
    #[cfg(unix)]
    fs::set_permissions(&data, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("Could not protect voice storage: {e}"))?;
    let model_dir = requested_models
        .map(Path::to_path_buf)
        .unwrap_or_else(|| data.join("models"));
    fs::create_dir_all(&model_dir).map_err(|e| format!("Could not prepare voice models: {e}"))?;
    #[cfg(unix)]
    fs::set_permissions(&model_dir, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("Could not protect voice models: {e}"))?;
    let runtime_root = data.join("runtime");
    fs::create_dir_all(&runtime_root)
        .map_err(|e| format!("Could not prepare the voice runtime: {e}"))?;
    cleanup_stale_runtime(&runtime_root);
    let runtime_dir = runtime_root.join(std::process::id().to_string());
    fs::create_dir_all(&runtime_dir)
        .map_err(|e| format!("Could not prepare the voice runtime: {e}"))?;
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    options.mode(0o600);
    let log = options
        .open(data.join("engine.log"))
        .map_err(|e| format!("Could not open voice engine log: {e}"))?;
    #[cfg(unix)]
    log.set_permissions(fs::Permissions::from_mode(0o600))
        .map_err(|e| format!("Could not protect the voice engine log: {e}"))?;
    let stderr = log.try_clone().map_err(|e| e.to_string())?;
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Could not reserve a local voice port: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    drop(listener);
    let url = format!("http://127.0.0.1:{port}");
    let mut command = Command::new(&executable);
    command
        .args(["--host", "127.0.0.1", "--port"])
        .arg(port.to_string())
        .arg("--data-dir")
        .arg(&data)
        .arg("--parent-pid")
        .arg(std::process::id().to_string())
        .env("VOICEBOX_MODELS_DIR", &model_dir)
        .env("VOICEBOX_CLOUD_ENABLED", "0")
        .env("TMPDIR", &runtime_dir)
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(stderr));
    if model_dir != data.join("models") {
        command.env("HF_HUB_OFFLINE", "1");
        command.env("TRANSFORMERS_OFFLINE", "1");
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("Could not start the local voice engine: {e}"))?;
    let address = format!("127.0.0.1:{port}")
        .parse()
        .map_err(|e| format!("Could not read the local voice port: {e}"))?;
    let started = Instant::now();
    loop {
        if TcpStream::connect_timeout(&address, Duration::from_millis(250)).is_ok() {
            *state = Some(ManagedServer {
                child,
                url: url.clone(),
                runtime_dir,
                model_dir,
            });
            return Ok(url);
        }
        if let Some(exit) = child.try_wait().map_err(|e| e.to_string())? {
            return Err(format!(
                "The local voice engine exited during startup ({exit}). Check the engine log in Polymath's Application Support folder."
            ));
        }
        if started.elapsed() >= STARTUP_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err("The local voice engine took too long to start. Check engine.log in Polymath's Application Support folder.".into());
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

#[cfg(not(test))]
fn base_url() -> String {
    managed_server()
        .lock()
        .ok()
        .and_then(|state| state.as_ref().map(|server| server.url.clone()))
        .unwrap_or_default()
}

#[cfg(test)]
fn base_url() -> String {
    test_base()
        .lock()
        .map(|base| base.clone())
        .unwrap_or_default()
}

#[cfg(test)]
fn test_base() -> &'static std::sync::Mutex<String> {
    static BASE_URL: std::sync::OnceLock<std::sync::Mutex<String>> = std::sync::OnceLock::new();
    BASE_URL.get_or_init(|| std::sync::Mutex::new(String::new()))
}

#[derive(Clone, Deserialize)]
pub(crate) struct Profile {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) language: String,
    pub(crate) voice_type: String,
}

enum Reply {
    Profiles(Vec<Profile>),
    Cloned(Profile),
}

pub(crate) struct Bridge {
    result: Option<Receiver<Result<Reply, String>>>,
    picker: Option<Receiver<Option<PathBuf>>>,
    pub(crate) profiles: Vec<Profile>,
    pub(crate) available: bool,
    pub(crate) busy: bool,
    pub(crate) notice: String,
    pub(crate) name: String,
    pub(crate) language: String,
    pub(crate) reference_text: String,
    pub(crate) sample: Option<PathBuf>,
    pub(crate) consent: bool,
    pub(crate) attempted: bool,
}

impl Default for Bridge {
    fn default() -> Self {
        Self {
            result: None,
            picker: None,
            profiles: Vec::new(),
            available: false,
            busy: false,
            notice: String::new(),
            name: String::new(),
            language: "en".into(),
            reference_text: String::new(),
            sample: None,
            consent: false,
            attempted: false,
        }
    }
}

#[cfg(not(test))]
fn stop_server(mut server: ManagedServer) {
    let _ = Command::new("/usr/bin/curl")
        .args([
            "--silent",
            "--noproxy",
            "*",
            "--max-time",
            "2",
            "--request",
            "POST",
        ])
        .arg(format!("{}/shutdown", server.url))
        .output();
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(6) {
        if server.child.try_wait().ok().flatten().is_some() {
            let _ = fs::remove_dir_all(&server.runtime_dir);
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = server.child.kill();
    let _ = server.child.wait();
    let _ = fs::remove_dir_all(&server.runtime_dir);
}

#[cfg(not(test))]
impl Drop for Bridge {
    fn drop(&mut self) {
        if let Ok(mut state) = managed_server().try_lock()
            && let Some(server) = state.take()
        {
            stop_server(server);
        }
    }
}

impl Bridge {
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.picker {
            match rx.try_recv() {
                Ok(path) => {
                    self.sample = path;
                    self.picker = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.picker = None,
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(200))
                }
            }
        }
        if let Some(rx) = &self.result {
            match rx.try_recv() {
                Ok(Ok(Reply::Profiles(profiles))) => {
                    self.profiles = profiles;
                    self.available = true;
                    self.busy = false;
                    self.result = None;
                    self.notice = "Local voice engine ready.".into();
                }
                Ok(Ok(Reply::Cloned(profile))) => {
                    self.profiles.retain(|existing| existing.id != profile.id);
                    self.profiles.push(profile);
                    self.available = true;
                    self.busy = false;
                    self.result = None;
                    self.name.clear();
                    self.reference_text.clear();
                    self.sample = None;
                    self.consent = false;
                    self.notice = "Voice added. Select it above to read aloud.".into();
                }
                Ok(Err(error)) => {
                    self.busy = false;
                    self.result = None;
                    self.notice = error;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.busy = false;
                    self.result = None;
                    self.notice = "The local voice engine did not finish the request.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(250))
                }
            }
        }
    }

    pub(crate) fn refresh(&mut self, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.attempted = true;
        self.notice = "Starting the local voice engine…".into();
        let (tx, rx) = mpsc::channel();
        self.result = Some(rx);
        let wake = ctx.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("voicebox-profiles".into())
            .spawn(move || {
                let result = request_json("GET", "/profiles", None)
                    .and_then(|value| {
                        serde_json::from_value::<Vec<Profile>>(value).map_err(|e| e.to_string())
                    })
                    .map(Reply::Profiles);
                let _ = tx.send(result);
                wake.request_repaint();
            })
        {
            self.busy = false;
            self.result = None;
            self.notice = format!("Could not start the voice engine: {error}");
        }
    }

    pub(crate) fn choose_sample(&mut self, ctx: &egui::Context) {
        if self.picker.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.picker = Some(rx);
        let wake = ctx.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("voicebox-sample-picker".into())
            .spawn(move || {
                let picked = pollster::block_on(
                    rfd::AsyncFileDialog::new()
                        .set_title("Choose a clear 10–30 second voice sample")
                        .add_filter(
                            "Audio",
                            &["wav", "mp3", "m4a", "ogg", "flac", "aac", "opus"],
                        )
                        .pick_file(),
                )
                .map(|file| file.path().to_path_buf());
                let _ = tx.send(picked);
                wake.request_repaint();
            })
        {
            self.picker = None;
            self.notice = format!("Could not open sample picker: {error}");
        }
    }

    pub(crate) fn clone_voice(&mut self, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        let Some(sample) = self.sample.clone() else {
            self.notice = "Choose a voice sample first.".into();
            return;
        };
        let name = self.name.trim().to_owned();
        let language = self.language.clone();
        let reference = self.reference_text.trim().to_owned();
        if name.is_empty() || reference.is_empty() {
            self.notice = "Enter a name and the words spoken in the sample.".into();
            return;
        }
        if !self.consent {
            self.notice = "Confirm that you have permission to use this voice.".into();
            return;
        }
        if !sample.is_file() {
            self.notice = "The voice sample is no longer available.".into();
            return;
        }
        self.busy = true;
        self.notice = "Creating your voice in Polymath…".into();
        let (tx, rx) = mpsc::channel();
        self.result = Some(rx);
        let wake = ctx.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("voicebox-clone".into())
            .spawn(move || {
                let result = create_clone(&name, &language, &sample, &reference).map(Reply::Cloned);
                let _ = tx.send(result);
                wake.request_repaint();
            })
        {
            self.busy = false;
            self.result = None;
            self.notice = format!("Could not start voice import: {error}");
        }
    }
}

fn curl(method: &str, endpoint: &str, body: Option<&Value>) -> Result<Vec<u8>, String> {
    #[cfg(not(test))]
    let base = ensure_server()?;
    #[cfg(test)]
    let base = base_url();
    let mut command = Command::new("/usr/bin/curl");
    command.args([
        "--silent",
        "--show-error",
        "--fail-with-body",
        "--noproxy",
        "*",
        "--connect-timeout",
        "2",
        "--max-time",
        "30",
        "--request",
        method,
    ]);
    if let Some(body) = body {
        command.args([
            "--header",
            "Content-Type: application/json",
            "--data",
            &body.to_string(),
        ]);
    }
    let output = command
        .arg(format!("{base}{endpoint}"))
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(api_error(&output.stdout, &output.stderr))
    }
}

fn request_json(method: &str, endpoint: &str, body: Option<&Value>) -> Result<Value, String> {
    let bytes = curl(method, endpoint, body)?;
    serde_json::from_slice(&bytes)
        .map_err(|e| format!("Voicebox returned an invalid response: {e}"))
}

fn api_error(stdout: &[u8], stderr: &[u8]) -> String {
    if let Ok(value) = serde_json::from_slice::<Value>(stdout) {
        if let Some(detail) = value.get("detail").and_then(Value::as_str) {
            return detail.to_owned();
        }
    }
    let detail = String::from_utf8_lossy(stderr).trim().to_owned();
    if detail.is_empty() {
        "The local voice engine did not complete the request.".into()
    } else if detail.contains("Failed to connect") || detail.contains("Connection refused") {
        "The local voice engine stopped. Reopen Voice settings to retry.".into()
    } else {
        detail
    }
}

fn create_clone(
    name: &str,
    language: &str,
    sample: &Path,
    reference: &str,
) -> Result<Profile, String> {
    let engine = if language == "en" {
        "luxtts"
    } else {
        "chatterbox"
    };
    let body = json!({"name": name, "language": language, "voice_type": "cloned", "default_engine": engine});
    let created = request_json("POST", "/profiles", Some(&body))?;
    let id = created
        .get("id")
        .and_then(Value::as_str)
        .ok_or("Voicebox omitted the new voice ID")?;
    let mut command = Command::new("/usr/bin/curl");
    command
        .args([
            "--silent",
            "--show-error",
            "--fail-with-body",
            "--noproxy",
            "*",
            "--connect-timeout",
            "2",
            "--max-time",
            "90",
            "--form-string",
        ])
        .arg(format!("reference_text={reference}"))
        .arg("--form")
        .arg(format!("file=@{}", sample.display()))
        .arg(format!("{}/profiles/{id}/samples", base_url()));
    let output = command.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        let _ = request_json("DELETE", &format!("/profiles/{id}"), None);
        return Err(format!(
            "Voice profile created, but sample upload failed: {}",
            api_error(&output.stdout, &output.stderr)
        ));
    }
    let refreshed = request_json("GET", &format!("/profiles/{id}"), None)?;
    serde_json::from_value(refreshed).map_err(|e| format!("Could not read new voice profile: {e}"))
}

/// A Voicebox profile is addressed by its server-generated UUID, never by a shell command.
pub(crate) fn profile_id(voice: &str) -> Option<&str> {
    let id = voice.strip_prefix("voicebox:")?;
    (id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')).then_some(id)
}

#[cfg(not(test))]
fn trained_models(profile: &str) -> Result<Option<PathBuf>, String> {
    if profile_id(&format!("voicebox:{profile}")).is_none() {
        return Err("The voice ID is invalid.".into());
    }
    let pack = crate::platform_paths::data_dir()
        .ok_or("Could not locate application storage")?
        .join("Voicebox/trained")
        .join(profile);
    if !pack.join("manifest.json").exists() {
        return Ok(None);
    }
    let bytes = fs::read(pack.join("manifest.json"))
        .map_err(|_| "The trained voice pack could not be read.")?;
    let manifest: Value =
        serde_json::from_slice(&bytes).map_err(|_| "The trained voice pack could not be read.")?;
    if manifest["format"] != 1
        || manifest["profile_id"] != profile
        || manifest["engine"] != "qwen"
        || manifest["model_size"] != "0.6B"
        || !pack.join("models").is_dir()
    {
        return Err("This trained voice pack is incomplete or incompatible.".into());
    }
    Ok(Some(pack.join("models")))
}

pub(crate) fn generate(
    text_file: &Path,
    profile: &str,
    cancel: &Arc<AtomicBool>,
) -> Result<PathBuf, String> {
    let text = std::fs::read_to_string(text_file).map_err(|e| e.to_string())?;
    if text.trim().is_empty() {
        return Err("There is no text to read aloud.".into());
    }
    if text.chars().count() > 50_000 {
        return Err("This document is too long for one Voicebox request. Select a passage to read with the cloned voice.".into());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Narration cancelled".into());
    }
    #[cfg(not(test))]
    let imported_models = trained_models(profile)?;
    #[cfg(not(test))]
    if let Some(models) = &imported_models {
        ensure_server_for(Some(models))?;
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Narration cancelled".into());
    }
    let selected = request_json("GET", &format!("/profiles/{profile}"), None)?;
    let language = selected
        .get("language")
        .and_then(Value::as_str)
        .unwrap_or("en");
    let engine = selected
        .get("default_engine")
        .and_then(Value::as_str)
        .filter(|name| matches!(*name, "luxtts" | "chatterbox" | "qwen" | "qwen_trained"))
        .unwrap_or(if language == "en" {
            "luxtts"
        } else {
            "chatterbox"
        });
    let trained = engine == "qwen_trained";
    #[cfg(not(test))]
    let trained = trained || (engine == "qwen" && imported_models.is_some());
    #[cfg(not(test))]
    {
        let models = if trained {
            imported_models
                .ok_or("The trained voice model is missing. Reinstall its voice pack.")?
        } else {
            crate::platform_paths::data_dir()
                .ok_or("Could not locate application storage")?
                .join("Voicebox/models")
        };
        ensure_server_for(Some(&models))?;
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Narration cancelled".into());
    }
    let engine = if trained { "qwen" } else { engine };
    let mut body = json!({"profile_id": profile, "text": text, "language": language, "engine": engine, "personality": false});
    if engine == "qwen" {
        body["model_size"] = json!("0.6B");
    }
    let created = request_json("POST", "/generate", Some(&body))?;
    let id = created
        .get("id")
        .and_then(Value::as_str)
        .ok_or("Voicebox omitted the speech ID")?;
    if !id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err("Voicebox returned an invalid speech ID.".into());
    }
    let started = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = request_json("POST", &format!("/generate/{id}/cancel"), None);
            return Err("Narration cancelled".into());
        }
        if started.elapsed() > Duration::from_secs(600) {
            return Err("Voicebox speech generation timed out.".into());
        }
        let state = request_json("GET", &format!("/history/{id}"), None)?;
        match state.get("status").and_then(Value::as_str).unwrap_or("") {
            "completed" => break,
            "failed" => {
                return Err(state
                    .get("error")
                    .and_then(Value::as_str)
                    .unwrap_or("Voicebox could not generate speech.")
                    .into());
            }
            _ => std::thread::sleep(Duration::from_secs(1)),
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Narration cancelled".into());
    }
    let output =
        std::env::temp_dir().join(format!("polymath-voicebox-{}-{id}.wav", std::process::id()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    options.open(&output).map_err(|e| e.to_string())?;
    let response = Command::new("/usr/bin/curl")
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--noproxy",
            "*",
            "--connect-timeout",
            "2",
            "--max-time",
            "300",
            "--max-filesize",
            "104857600",
            "--output",
        ])
        .arg(&output)
        .arg(format!(
            "{}/history/{id}/export-audio?format=wav",
            base_url()
        ))
        .output()
        .map_err(|e| e.to_string())?;
    if !response.status.success() {
        let _ = std::fs::remove_file(&output);
        return Err(api_error(&response.stdout, &response.stderr));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn creates_a_voice_and_generates_audio_using_only_local_api() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock Voicebox");
        listener.set_nonblocking(true).expect("nonblocking mock");
        let port = listener.local_addr().expect("mock address").port();
        *test_base().lock().expect("test base") = format!("http://127.0.0.1:{port}");
        let profile = "11111111-1111-1111-1111-111111111111";
        let speech = "22222222-2222-2222-2222-222222222222";
        let server = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(8);
            let mut served = 0;
            while served < 7 && Instant::now() < deadline {
                let Ok((mut stream, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                };
                stream
                    .set_nonblocking(false)
                    .expect("blocking request read");
                let mut request = [0u8; 8192];
                let size = stream.read(&mut request).expect("read request");
                let line = String::from_utf8_lossy(&request[..size]);
                let body = if line.starts_with("POST /profiles ") {
                    format!("{{\"id\":\"{profile}\"}}").into_bytes()
                } else if line.starts_with(&format!("POST /profiles/{profile}/samples")) {
                    br#"{"id":"sample"}"#.to_vec()
                } else if line.starts_with(&format!("GET /profiles/{profile}")) {
                    format!("{{\"id\":\"{profile}\",\"name\":\"My voice\",\"language\":\"en\",\"sample_count\":1,\"voice_type\":\"cloned\"}}").into_bytes()
                } else if line.starts_with("POST /generate") {
                    format!("{{\"id\":\"{speech}\"}}").into_bytes()
                } else if line.starts_with(&format!("GET /history/{speech}/export-audio")) {
                    b"RIFFmock-audio".to_vec()
                } else if line.starts_with(&format!("GET /history/{speech}")) {
                    br#"{"status":"completed"}"#.to_vec()
                } else {
                    panic!("unexpected request: {line}");
                };
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(header.as_bytes()).expect("write header");
                stream.write_all(&body).expect("write body");
                served += 1;
            }
            assert_eq!(served, 7, "all local Voicebox calls were made");
        });
        let sample =
            std::env::temp_dir().join(format!("polymath-voicebox-test-{}.wav", std::process::id()));
        std::fs::write(&sample, b"RIFFsample").expect("write sample");
        let created =
            create_clone("My voice", "en", &sample, "Sample words").expect("create profile");
        assert_eq!(created.id, profile);
        assert_eq!(created.name, "My voice");
        let text =
            std::env::temp_dir().join(format!("polymath-voicebox-test-{}.txt", std::process::id()));
        std::fs::write(&text, "Read this with my voice.").expect("write test text");
        let audio =
            generate(&text, profile, &Arc::new(AtomicBool::new(false))).expect("generate speech");
        assert_eq!(
            std::fs::read(&audio).expect("read audio"),
            b"RIFFmock-audio"
        );
        let _ = std::fs::remove_file(audio);
        let _ = std::fs::remove_file(text);
        let _ = std::fs::remove_file(sample);
        server.join().expect("mock Voicebox server");
        *test_base().lock().expect("test base") = String::new();
    }
}
