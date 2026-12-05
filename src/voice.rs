//! Local speech input and PDF narration. No network service is started.
use crate::Workspace;
use pdfcraft_engine::export::{ExportSource, Exporter};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{
    fs::{self, OpenOptions},
    io::{BufWriter, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    time::Duration,
};

const LANGUAGES: &[(&str, &str)] = &[
    ("Detect language", "auto"),
    ("English", "en"),
    ("Hindi", "hi"),
    ("Assamese", "as"),
    ("Bengali", "bn"),
    ("Gujarati", "gu"),
    ("Marathi", "mr"),
    ("Tamil", "ta"),
    ("Telugu", "te"),
    ("Kannada", "kn"),
    ("Malayalam", "ml"),
    ("Nepali", "ne"),
    ("Punjabi", "pa"),
    ("Sanskrit", "sa"),
    ("Sindhi", "sd"),
    ("Urdu", "ur"),
    ("Spanish", "es"),
    ("French", "fr"),
    ("German", "de"),
    ("Italian", "it"),
    ("Portuguese", "pt"),
    ("Arabic", "ar"),
    ("Russian", "ru"),
    ("Japanese", "ja"),
    ("Korean", "ko"),
    ("Chinese", "zh"),
];

pub(crate) const POCKET_VOICE: &str = "Raphael (Pocket Fast)";
#[cfg(target_os = "windows")]
const WINDOWS_NARRATION_MAX_BYTES: usize = 4 * 1024 * 1024;

pub(crate) fn supported() -> bool {
    #[cfg(target_os = "windows")]
    {
        windows_speech_helper().is_some() && windows_whisper().is_some()
    }
    #[cfg(not(target_os = "windows"))]
    {
        cfg!(target_os = "macos")
    }
}

pub(crate) fn available_in_ui(ctx: &egui::Context) -> bool {
    supported() && !crate::mobile::enabled(ctx)
}

pub(crate) fn narration_supported() -> bool {
    #[cfg(target_os = "windows")]
    {
        windows_speech_helper().is_some()
    }
    #[cfg(not(target_os = "windows"))]
    {
        cfg!(any(target_os = "macos", target_os = "android"))
    }
}

pub(crate) fn narration_available_in_ui(ctx: &egui::Context) -> bool {
    #[cfg(target_os = "android")]
    {
        let _ = ctx;
        polymath_android_platform::voice_available()
    }
    #[cfg(not(target_os = "android"))]
    {
        narration_supported() && !crate::mobile::enabled(ctx)
    }
}

fn narration_temp_dir() -> Result<PathBuf, String> {
    #[cfg(target_os = "android")]
    {
        let path = polymath_android_platform::files_dir()
            .ok_or("Android private storage is unavailable")?
            .join("narration");
        fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        Ok(path)
    }
    #[cfg(target_os = "windows")]
    {
        let path = crate::platform_paths::data_dir()
            .ok_or("Windows application storage is unavailable")?
            .join("narration");
        fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        Ok(path)
    }
    #[cfg(not(any(target_os = "android", target_os = "windows")))]
    {
        Ok(std::env::temp_dir())
    }
}

fn narration_unavailable_reason() -> &'static str {
    if cfg!(target_os = "windows") {
        "The Windows read-aloud helper is missing from this installation."
    } else {
        unavailable_reason()
    }
}

pub(crate) fn unavailable_reason() -> &'static str {
    if cfg!(target_os = "android") {
        "Dictation is not available in this Android build."
    } else if cfg!(target_os = "windows") {
        "The Windows recorder, local Whisper executable or speech model is missing."
    } else {
        "Read aloud and dictation require the macOS speech helpers."
    }
}

#[cfg(target_os = "windows")]
fn windows_speech_helper() -> Option<PathBuf> {
    let executable_directory = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(ToOwned::to_owned));
    std::env::var_os("POLYMATH_WINDOWS_HELPER_DIR")
        .map(PathBuf::from)
        .into_iter()
        .chain(executable_directory)
        .map(|directory| directory.join("PolymathWindowsSpeech.exe"))
        .find(|path| path.is_file())
}

#[cfg(target_os = "windows")]
fn windows_speech_command() -> Option<Command> {
    windows_speech_helper().map(windows_hidden_command)
}

#[cfg(target_os = "windows")]
fn windows_hidden_command(executable: PathBuf) -> Command {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(executable);
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(target_os = "windows")]
fn recover_windows_dictation() {
    static RECOVERY: std::sync::Once = std::sync::Once::new();
    RECOVERY.call_once(|| {
        if let Some(mut command) = windows_speech_command() {
            let _ = std::thread::Builder::new()
                .name("Polymath dictation recovery".into())
                .spawn(move || {
                    let _ = command
                        .arg("--recover-dictation")
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                });
        }
    });
}

#[cfg(target_os = "windows")]
fn windows_whisper() -> Option<(PathBuf, PathBuf)> {
    let executable = std::env::current_exe().ok()?;
    let speech = executable.parent()?.join("speech");
    let whisper = std::env::var_os("POLYMATH_WHISPER_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| speech.join("whisper-cli.exe"));
    let model = std::env::var_os("POLYMATH_WHISPER_MODEL")
        .map(PathBuf::from)
        .unwrap_or_else(|| speech.join("models/ggml-small-q5_1.bin"));
    (whisper.is_file() && model.is_file()).then_some((whisper, model))
}

fn dictation_temp_dir() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        let path = crate::platform_paths::data_dir()
            .ok_or("Windows application storage is unavailable")?
            .join("dictation");
        fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        Ok(path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(std::env::temp_dir())
    }
}

fn pocket_embedding() -> Option<PathBuf> {
    let path = crate::platform_paths::data_dir()?.join("PocketTTS/samantha.safetensors");
    path.is_file().then_some(path)
}

fn pocket_helper() -> Option<PathBuf> {
    let path = std::env::current_exe()
        .ok()?
        .parent()?
        .join("PolymathPocketSpeech");
    path.is_file().then_some(path)
}

struct Dictation {
    child: Child,
    workspace: Workspace,
    focus: Option<egui::Id>,
    stopping: bool,
    stage: DictationStage,
}

enum DictationStage {
    Recording { audio: PathBuf },
    Transcribing { audio: PathBuf, output: PathBuf },
}

pub struct DictationResult {
    pub text: String,
    pub workspace: Workspace,
    pub focus: Option<egui::Id>,
}

pub struct Narration {
    #[cfg(target_os = "android")]
    android_job: Option<Receiver<crate::android_voice::Event>>,
    preparing: Option<Receiver<Result<PathBuf, String>>>,
    generating: Option<Receiver<Result<PathBuf, String>>>,
    cancelled: Arc<AtomicBool>,
    child: Option<Child>,
    text_path: Option<PathBuf>,
    audio_path: Option<PathBuf>,
    pocket_state: Option<PathBuf>,
    voice: String,
    rate_wpm: u32,
    selection_text: Option<String>,
    pub status: String,
}

impl Default for Narration {
    fn default() -> Self {
        Self {
            #[cfg(target_os = "android")]
            android_job: None,
            preparing: None,
            generating: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            child: None,
            text_path: None,
            audio_path: None,
            pocket_state: None,
            voice: String::new(),
            rate_wpm: 190,
            selection_text: None,
            status: String::new(),
        }
    }
}

impl Narration {
    pub fn busy(&self) -> bool {
        #[cfg(target_os = "android")]
        if self.android_job.is_some() {
            return true;
        }
        self.preparing.is_some() || self.generating.is_some() || self.child.is_some()
    }

    pub fn start(&mut self, source: ExportSource, page: usize, voice: &str, rate_wpm: u32) {
        if !narration_supported() {
            self.status = narration_unavailable_reason().into();
            return;
        }
        self.stop();
        self.cancelled = Arc::new(AtomicBool::new(false));
        self.voice = if cfg!(target_os = "android") {
            POCKET_VOICE
        } else {
            voice
        }
        .to_string();
        self.rate_wpm = rate_wpm.clamp(140, 260);
        self.status = format!("Preparing text from page {}…", page + 1);
        let (tx, rx) = mpsc::channel();
        let cancelled = self.cancelled.clone();
        std::thread::spawn(move || {
            let result = extract_text(source, page, &cancelled);
            if cancelled.load(Ordering::Relaxed) {
                if let Ok(path) = result {
                    let _ = fs::remove_file(path);
                }
            } else if let Err(mpsc::SendError(Ok(path))) = tx.send(result) {
                // Stop can drop the receiver after the worker's cancellation check.
                let _ = fs::remove_file(path);
            }
        });
        self.preparing = Some(rx);
    }

    pub fn start_text(&mut self, text: &str, voice: &str, rate_wpm: u32) {
        if !narration_supported() {
            self.status = narration_unavailable_reason().into();
            return;
        }
        let text = text.trim();
        if self.busy() && self.voice == voice && self.selection_text.as_deref() == Some(text) {
            return;
        }
        self.stop();
        self.cancelled = Arc::new(AtomicBool::new(false));
        if text.is_empty() {
            self.status = "Select text to read aloud.".into();
            return;
        }
        #[cfg(target_os = "windows")]
        if text.len() > WINDOWS_NARRATION_MAX_BYTES {
            self.status = "The passage exceeds the 4 MiB narration limit.".into();
            return;
        }
        #[cfg(target_os = "android")]
        if let Err(error) = crate::android_voice::validate_text(text) {
            self.status = error;
            return;
        }
        let mut random = [0u8; 8];
        if let Err(error) = getrandom::fill(&mut random) {
            self.status = format!("Could not prepare narration: {error}");
            return;
        }
        let directory = match narration_temp_dir() {
            Ok(directory) => directory,
            Err(error) => {
                self.status = error;
                return;
            }
        };
        let path = directory.join(format!(
            "polymath-selection-{}-{}.txt",
            std::process::id(),
            u64::from_le_bytes(random)
        ));
        let result = (|| -> Result<(), String> {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            options.mode(0o600);
            let mut file = options.open(&path).map_err(|error| error.to_string())?;
            file.write_all(text.as_bytes())
                .map_err(|error| error.to_string())
        })();
        if let Err(error) = result {
            let _ = fs::remove_file(&path);
            self.status = format!("Could not prepare narration: {error}");
            return;
        }
        self.voice = if cfg!(target_os = "android") {
            POCKET_VOICE
        } else {
            voice
        }
        .to_owned();
        self.rate_wpm = rate_wpm.clamp(140, 260);
        self.status = "Preparing selected text…".into();
        self.selection_text = Some(text.to_owned());
        self.text_path = Some(path.clone());
        let (tx, rx) = mpsc::channel();
        let _ = tx.send(Ok(path));
        self.preparing = Some(rx);
    }

    #[cfg(target_os = "android")]
    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some(receiver) = &self.preparing {
            let result = match receiver.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Text preparation stopped unexpectedly".into()))
                }
            };
            if let Some(result) = result {
                self.preparing = None;
                match result {
                    Ok(path) => {
                        self.text_path = Some(path.clone());
                        let result = fs::read_to_string(path)
                            .map_err(|error| error.to_string())
                            .and_then(|text| {
                                crate::android_voice::start(&text, self.cancelled.clone(), ctx)
                            });
                        self.clean_text();
                        match result {
                            Ok(receiver) => {
                                self.android_job = Some(receiver);
                                self.status = "Preparing Raphael…".into();
                            }
                            Err(error) => self.status = error,
                        }
                    }
                    Err(error) => self.status = error,
                }
            }
        }
        let mut finished = false;
        if let Some(receiver) = &self.android_job {
            loop {
                match receiver.try_recv() {
                    Ok(crate::android_voice::Event::Preparing) => {
                        self.status = "Preparing Raphael…".into()
                    }
                    Ok(crate::android_voice::Event::Speaking) => {
                        self.status = "Reading with Raphael".into()
                    }
                    Ok(crate::android_voice::Event::Finished(result)) => {
                        self.status = match result {
                            Ok(()) if self.cancelled.load(Ordering::Acquire) => {
                                "Narration stopped".into()
                            }
                            Ok(()) => "Finished reading".into(),
                            Err(error) => error,
                        };
                        finished = true;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.status = "Narration stopped unexpectedly".into();
                        finished = true;
                        break;
                    }
                }
            }
        }
        if finished {
            self.android_job = None;
        }
        if self.busy() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some(result) = self.preparing.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.preparing = None;
            match result {
                Ok(path) => {
                    if cfg!(target_os = "windows") {
                        self.start_system_voice(path);
                    } else if self.voice == POCKET_VOICE {
                        let state = path.with_extension("speech-state.json");
                        self.text_path = Some(path.clone());
                        self.pocket_state = Some(state.clone());
                        let result = pocket_helper()
                            .zip(pocket_embedding())
                            .ok_or_else(|| {
                                "The fast voice is not installed on this Mac.".to_owned()
                            })
                            .and_then(|(helper, embedding)| {
                                Command::new(helper)
                                    .arg("--text")
                                    .arg(path)
                                    .arg("--voice")
                                    .arg(embedding)
                                    .arg("--state")
                                    .arg(state)
                                    .arg("--parent-pid")
                                    .arg(std::process::id().to_string())
                                    .arg("--rate")
                                    .arg("0.85")
                                    .stdout(Stdio::null())
                                    .stderr(Stdio::null())
                                    .spawn()
                                    .map_err(|e| e.to_string())
                            });
                        match result {
                            Ok(child) => {
                                self.child = Some(child);
                                self.status = "Preparing fast voice…".into();
                            }
                            Err(error) => {
                                self.clean_text();
                                self.status = error;
                            }
                        }
                    } else if let Some(profile) = crate::voicebox::profile_id(&self.voice) {
                        let (tx, rx) = mpsc::channel();
                        let profile = profile.to_owned();
                        let text = path.clone();
                        let cancelled = self.cancelled.clone();
                        let wake = ctx.clone();
                        self.text_path = Some(path);
                        self.generating = Some(rx);
                        self.status =
                            "Generating speech locally… Playback starts when audio is ready."
                                .into();
                        if let Err(error) = std::thread::Builder::new()
                            .name("voicebox-narration".into())
                            .spawn(move || {
                                let result = crate::voicebox::generate(&text, &profile, &cancelled);
                                if cancelled.load(Ordering::Relaxed) {
                                    if let Ok(path) = result {
                                        let _ = fs::remove_file(path);
                                    }
                                } else {
                                    let _ = tx.send(result);
                                    wake.request_repaint();
                                }
                            })
                        {
                            self.generating = None;
                            self.clean_text();
                            self.status =
                                format!("Could not start cloned-voice narration: {error}");
                        }
                    } else {
                        self.start_system_voice(path);
                    }
                }
                Err(error) => self.status = error,
            }
        }
        if let Some(result) = self.generating.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.generating = None;
            match result {
                Ok(path) => {
                    let player = if cfg!(target_os = "macos") {
                        "/usr/bin/afplay"
                    } else {
                        "ffplay"
                    };
                    let mut child = Command::new(player);
                    if !cfg!(target_os = "macos") {
                        child.args(["-nodisp", "-autoexit"]);
                    }
                    match child.arg(&path).spawn() {
                        Ok(child) => {
                            self.child = Some(child);
                            self.audio_path = Some(path);
                            self.status = "Reading with your cloned voice".into();
                        }
                        Err(error) => {
                            let _ = fs::remove_file(path);
                            self.status = format!("Could not play Voicebox speech: {error}");
                            self.clean_text();
                        }
                    }
                }
                Err(error) => {
                    self.status = error;
                    self.clean_text();
                }
            }
        }
        if let Some(result) = self
            .child
            .as_mut()
            .and_then(|child| child.try_wait().ok())
            .flatten()
        {
            #[cfg(target_os = "windows")]
            let system_error = if !result.success() {
                use std::io::Read as _;
                self.child.as_mut().and_then(|child| {
                    let mut message = String::new();
                    child
                        .stderr
                        .take()?
                        .take(4096)
                        .read_to_string(&mut message)
                        .ok()?;
                    let message = message.trim();
                    (!message.is_empty()).then(|| format!("Windows narration failed: {message}"))
                })
            } else {
                None
            };
            #[cfg(not(target_os = "windows"))]
            let system_error = None;
            self.child = None;
            let pocket_error = self.pocket_status().and_then(|value| {
                (value["phase"] == "error").then(|| {
                    value["message"]
                        .as_str()
                        .unwrap_or("Fast voice failed")
                        .to_owned()
                })
            });
            self.clean_text();
            self.status = system_error.or(pocket_error).unwrap_or_else(|| {
                if result.success() {
                    "Finished reading"
                } else {
                    "Narration stopped"
                }
                .into()
            });
        }
    }

    #[cfg(not(target_os = "android"))]
    fn start_system_voice(&mut self, path: PathBuf) {
        let result = (|| -> Result<Child, String> {
            let rate = self.rate_wpm.to_string();
            #[cfg(target_os = "windows")]
            let mut command = {
                let mut command =
                    windows_speech_command().ok_or_else(narration_unavailable_reason)?;
                command
                    .args([
                        "--speak",
                        "--voice",
                        &self.voice,
                        "--rate",
                        &rate,
                        "--text-file",
                    ])
                    .arg(&path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped());
                command
            };
            #[cfg(not(target_os = "windows"))]
            let mut command = {
                let mut command = Command::new("/usr/bin/say");
                command
                    .args(["-v", &self.voice, "-r", &rate, "-f"])
                    .arg(&path);
                command
            };
            command.spawn().map_err(|error| error.to_string())
        })();
        match result {
            Ok(child) => {
                self.child = Some(child);
                self.text_path = Some(path);
                self.status = format!("Reading with {}", self.voice);
            }
            Err(error) => {
                let _ = fs::remove_file(path);
                self.clean_text();
                self.status = format!("Could not start narration: {error}");
            }
        }
    }

    pub fn stop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        #[cfg(target_os = "android")]
        {
            self.android_job = None;
        }
        self.preparing = None;
        self.generating = None;
        if let Some(mut child) = self.child.take() {
            if self.pocket_state.is_some() {
                // Let the native owner stop audio and reap its model process first.
                let _ = Command::new("/bin/kill")
                    .args(["-TERM", &child.id().to_string()])
                    .status();
                let deadline = std::time::Instant::now() + Duration::from_secs(2);
                while std::time::Instant::now() < deadline {
                    if matches!(child.try_wait(), Ok(Some(_))) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        self.clean_text();
        self.status = "Narration stopped".into();
    }

    pub(crate) fn hud_state(&self, label: &str, reduce_motion: bool) -> serde_json::Value {
        let pocket = self.pocket_status();
        let phase = if self.child.is_some() && self.pocket_state.is_some() {
            pocket
                .as_ref()
                .and_then(|v| v["phase"].as_str())
                .unwrap_or("preparing")
        } else if self.child.is_some() {
            "speaking"
        } else if self.preparing.is_some() || self.generating.is_some() {
            "preparing"
        } else if self.status.is_empty()
            || self.status == "Finished reading"
            || self.status == "Narration stopped"
        {
            "idle"
        } else {
            "error"
        };
        serde_json::json!({"phase":phase, "voice":label, "message":self.status,
            "audioPath":self.audio_path, "reduceMotion":reduce_motion})
    }

    fn pocket_status(&self) -> Option<serde_json::Value> {
        serde_json::from_slice(&fs::read(self.pocket_state.as_ref()?).ok()?).ok()
    }

    fn clean_text(&mut self) {
        if let Some(path) = self.pocket_state.take() {
            let _ = fs::remove_file(path);
        }
        self.selection_text = None;
        if let Some(path) = self.text_path.take() {
            let _ = fs::remove_file(path);
        }
        if let Some(path) = self.audio_path.take() {
            let _ = fs::remove_file(path);
        }
    }
}

impl Drop for Narration {
    fn drop(&mut self) {
        self.stop();
    }
}

fn narration_pages(
    current: usize,
    total: usize,
    current_page_only: bool,
) -> Result<std::ops::Range<usize>, String> {
    if current >= total {
        return Err("This PDF page is unavailable.".into());
    }
    Ok(current..if current_page_only {
        current + 1
    } else {
        total
    })
}

fn extract_text(
    source: ExportSource,
    page: usize,
    cancelled: &AtomicBool,
) -> Result<PathBuf, String> {
    let pages = narration_pages(page, source.pages, cfg!(target_os = "android"))?;
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let path = narration_temp_dir()?.join(format!(
        "polymath-narration-{}-{}.txt",
        std::process::id(),
        u64::from_le_bytes(random)
    ));
    let result = (|| -> Result<(), String> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let file = options.open(&path).map_err(|e| e.to_string())?;
        let mut out = BufWriter::new(file);
        let mut exporter = Exporter::from_source(source.clone());
        let mut found = false;
        #[cfg(target_os = "android")]
        let mut character_count = 0;
        #[cfg(target_os = "windows")]
        let mut byte_count = 0;
        for index in pages {
            if cancelled.load(Ordering::Relaxed) {
                return Err("Narration cancelled".into());
            }
            let text = match exporter.text(index) {
                Ok(text) => text,
                Err(error) if error.contains("no text layer") => continue,
                Err(error) => return Err(error),
            };
            if !text.trim().is_empty() {
                #[cfg(target_os = "android")]
                {
                    character_count += text.trim().chars().count() + 2;
                    if character_count > crate::android_voice::MAX_PASSAGE_CHARS {
                        return Err("This PDF page contains too much text to read at once. Choose a shorter page.".into());
                    }
                }
                #[cfg(target_os = "windows")]
                {
                    byte_count += text.trim().len() + 2;
                    if byte_count > WINDOWS_NARRATION_MAX_BYTES {
                        return Err(
                            "The remaining PDF text exceeds the 4 MiB narration limit.".into()
                        );
                    }
                }
                writeln!(out, "{}\n", text.trim()).map_err(|e| e.to_string())?;
                found = true;
            }
        }
        out.flush().map_err(|e| e.to_string())?;
        if !found {
            return Err(
                "This PDF has no readable text layer. Run OCR in Reader before narrating it."
                    .into(),
            );
        }
        Ok(())
    })();
    match result {
        Ok(()) => Ok(path),
        Err(error) => {
            let _ = fs::remove_file(&path);
            Err(error)
        }
    }
}

pub struct Voice {
    dictation: Option<Dictation>,
    pub narration: Narration,
    pub language: String,
    pub voice: String,
    pub rate_wpm: u32,
    pub voices: Vec<(String, String)>,
    pub voicebox: crate::voicebox::Bridge,
    pub settings_read_aloud: bool,
    pub panel_open: bool,
    pub last_transcript: String,
    pub tts_text: String,
    pub notice: String,
}

impl Default for Voice {
    fn default() -> Self {
        #[cfg(target_os = "windows")]
        recover_windows_dictation();
        let voices = installed_voices();
        let voice = preferred_voice(&voices);
        Self {
            dictation: None,
            narration: Narration::default(),
            language: "auto".into(),
            voice,
            rate_wpm: 190,
            voices,
            voicebox: crate::voicebox::Bridge::default(),
            settings_read_aloud: true,
            panel_open: false,
            last_transcript: String::new(),
            tts_text: String::new(),
            notice: String::new(),
        }
    }
}

impl Voice {
    pub fn recording(&self) -> bool {
        self.dictation
            .as_ref()
            .is_some_and(|d| matches!(d.stage, DictationStage::Recording { .. }) && !d.stopping)
    }
    pub fn transcribing(&self) -> bool {
        self.dictation.as_ref().is_some_and(|d| d.stopping)
    }
    pub fn busy(&self) -> bool {
        self.dictation.is_some() || self.narration.busy()
    }
    pub fn start_dictation(
        &mut self,
        workspace: Workspace,
        focus: Option<egui::Id>,
    ) -> Result<(), String> {
        if !supported() {
            return Err(unavailable_reason().into());
        }
        if self.dictation.is_some() {
            return Err("Dictation is already running.".into());
        }
        #[cfg(target_os = "windows")]
        let mut recorder = {
            let mut command = windows_speech_command().ok_or_else(unavailable_reason)?;
            command
                .arg("--record-owned")
                .arg(std::process::id().to_string());
            command
        };
        #[cfg(not(target_os = "windows"))]
        let mut recorder = {
            let helper = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .with_file_name("PolymathRecorder");
            if !helper.is_file() {
                return Err(
                    "The local microphone helper is missing from this Polymath installation."
                        .into(),
                );
            }
            Command::new(helper)
        };
        let mut random = [0u8; 8];
        getrandom::fill(&mut random).map_err(|e| e.to_string())?;
        let audio = dictation_temp_dir()?.join(format!(
            "polymath-dictation-{}-{}.wav",
            std::process::id(),
            u64::from_le_bytes(random)
        ));
        let child = recorder
            .arg(&audio)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Could not start dictation: {e}"))?;
        self.dictation = Some(Dictation {
            child,
            workspace,
            focus,
            stopping: false,
            stage: DictationStage::Recording { audio },
        });
        self.notice = "Listening locally. Press the microphone again to insert.".into();
        Ok(())
    }
    pub fn stop_dictation(&mut self) -> Result<(), String> {
        let Some(dictation) = self.dictation.as_mut() else {
            return Ok(());
        };
        if !dictation.stopping {
            dictation
                .child
                .stdin
                .take()
                .ok_or("Speech helper input closed")?
                .write_all(b"\n")
                .map_err(|e| e.to_string())?;
            dictation.stopping = true;
            self.notice = "Transcribing locally…".into();
        }
        Ok(())
    }
    pub fn poll(&mut self, ctx: &egui::Context) -> Option<DictationResult> {
        self.narration.poll(ctx);
        let finished = self
            .dictation
            .as_mut()
            .and_then(|d| d.child.try_wait().ok())
            .is_some_and(|s| s.is_some());
        if !finished {
            return None;
        }
        let dictation = self.dictation.take()?;
        let target = (dictation.workspace, dictation.focus);
        match (dictation.stage, dictation.child.wait_with_output()) {
            (DictationStage::Recording { audio }, Ok(output)) if output.status.success() => {
                if !dictation_temp_dir().is_ok_and(|directory| audio.starts_with(directory))
                    || !audio.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                        n.starts_with("polymath-dictation-") && n.ends_with(".wav")
                    })
                    || !audio.is_file()
                {
                    remove_dictation_files(&audio, None);
                    self.notice = "The microphone recording could not be found.".into();
                    self.panel_open = true;
                    return None;
                }
                match self.start_transcription(audio, target.0, target.1) {
                    Ok(()) => None,
                    Err(error) => {
                        self.notice = error;
                        self.panel_open = true;
                        None
                    }
                }
            }
            (DictationStage::Transcribing { audio, output }, Ok(result)) => {
                let transcript_file = transcript_path(&output);
                let text = fs::read_to_string(&transcript_file)
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                remove_dictation_files(&audio, Some(&output));
                if !result.status.success() {
                    self.notice = format!(
                        "Local transcription failed: {}",
                        String::from_utf8_lossy(&result.stderr).trim()
                    );
                    self.panel_open = true;
                    None
                } else if text.is_empty() {
                    self.notice = "No speech was recognized.".into();
                    self.panel_open = true;
                    None
                } else {
                    self.last_transcript = text.clone();
                    self.notice = "Dictation ready".into();
                    Some(DictationResult {
                        text,
                        workspace: target.0,
                        focus: target.1,
                    })
                }
            }
            (DictationStage::Recording { audio }, Ok(output)) => {
                remove_dictation_files(&audio, None);
                self.notice = String::from_utf8_lossy(&output.stderr).trim().to_string();
                self.panel_open = true;
                None
            }
            (DictationStage::Transcribing { audio, output }, Err(error)) => {
                remove_dictation_files(&audio, Some(&output));
                self.notice = format!("Local transcription failed: {error}");
                self.panel_open = true;
                None
            }
            (DictationStage::Recording { audio }, Err(error)) => {
                remove_dictation_files(&audio, None);
                self.notice = format!("Microphone recording failed: {error}");
                self.panel_open = true;
                None
            }
        }
    }
    fn start_transcription(
        &mut self,
        audio: PathBuf,
        workspace: Workspace,
        focus: Option<egui::Id>,
    ) -> Result<(), String> {
        let output = audio.with_extension("transcript");
        let language = self.language.split('-').next().unwrap_or("en");
        #[cfg(target_os = "windows")]
        let mut command = match (windows_speech_command(), windows_whisper()) {
            (Some(mut command), Some((whisper, model))) => {
                command
                    .arg("--transcribe")
                    .arg(std::process::id().to_string())
                    .arg(whisper)
                    .arg(model)
                    .arg(&audio)
                    .arg(&output)
                    .arg(language)
                    .stdin(Stdio::piped());
                command
            }
            _ => {
                remove_dictation_files(&audio, None);
                return Err(unavailable_reason().into());
            }
        };
        #[cfg(not(target_os = "windows"))]
        let mut command = match whisper_command() {
            Ok((mut command, model)) => {
                command
                    .arg("-m")
                    .arg(model)
                    .arg("-f")
                    .arg(&audio)
                    .args(["-l", language, "-nt", "-np", "-otxt", "-of"])
                    .arg(&output)
                    .stdin(Stdio::null());
                command
            }
            Err(error) => {
                remove_dictation_files(&audio, None);
                return Err(error);
            }
        };
        let child = command
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                remove_dictation_files(&audio, None);
                format!("Could not start local Whisper: {e}")
            })?;
        self.dictation = Some(Dictation {
            child,
            workspace,
            focus,
            stopping: true,
            stage: DictationStage::Transcribing { audio, output },
        });
        self.notice = "Transcribing with the bundled local Whisper model…".into();
        Ok(())
    }
    pub fn languages() -> &'static [(&'static str, &'static str)] {
        LANGUAGES
    }
}

#[cfg(not(target_os = "windows"))]
fn whisper_command() -> Result<(Command, PathBuf), String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let whisper = executable.with_file_name("PolymathWhisper");
    let model = executable
        .parent()
        .and_then(|path| path.parent())
        .ok_or("Could not locate Polymath's bundled speech model")?
        .join("Resources/models/ggml-small-q5_1.bin");
    if !whisper.is_file() || !model.is_file() {
        return Err("The local Whisper model is missing from this Polymath installation.".into());
    }
    Ok((Command::new(whisper), model))
}

impl Drop for Voice {
    fn drop(&mut self) {
        if let Some(mut dictation) = self.dictation.take() {
            stop_dictation_child(&mut dictation.child);
            match dictation.stage {
                DictationStage::Recording { audio } => {
                    remove_dictation_files(&audio, None);
                }
                DictationStage::Transcribing { audio, output } => {
                    remove_dictation_files(&audio, Some(&output));
                }
            }
        }
    }
}

fn stop_dictation_child(child: &mut Child) {
    #[cfg(target_os = "windows")]
    {
        drop(child.stdin.take());
        for _ in 0..40 {
            match child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => std::thread::sleep(Duration::from_millis(50)),
                Err(_) => break,
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn remove_dictation_files(audio: &std::path::Path, output: Option<&std::path::Path>) {
    let delete = |path: &std::path::Path| match fs::remove_file(path) {
        Ok(()) => true,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
    let audio_removed = delete(audio);
    let text_removed = output.is_none_or(|prefix| delete(&transcript_path(prefix)));
    if cfg!(target_os = "windows") && audio_removed && text_removed {
        let _ = delete(&audio.with_extension("job"));
    }
}

fn transcript_path(output: &std::path::Path) -> PathBuf {
    PathBuf::from(format!("{}.txt", output.display()))
}

#[cfg(target_os = "windows")]
fn installed_voices() -> Vec<(String, String)> {
    #[derive(serde::Deserialize)]
    struct InstalledVoice {
        name: String,
        language: String,
    }

    windows_speech_command()
        .and_then(|mut command| command.arg("--voices").output().ok())
        .filter(|output| output.status.success())
        .and_then(|output| serde_json::from_slice::<Vec<InstalledVoice>>(&output.stdout).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|voice| (voice.name, voice.language))
        .collect()
}

#[cfg(not(target_os = "windows"))]
fn installed_voices() -> Vec<(String, String)> {
    if cfg!(target_os = "android") {
        return vec![(POCKET_VOICE.to_owned(), "en_US".to_owned())];
    }
    if !supported() {
        return Vec::new();
    }
    let Ok(output) = Command::new("/usr/bin/say").args(["-v", "?"]).output() else {
        return Vec::new();
    };
    let mut voices: Vec<_> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let before_sample = line.split_once('#')?.0.trim();
            let (name, language) = before_sample.rsplit_once(char::is_whitespace)?;
            let language = language.trim();
            if !language.contains('_') {
                return None;
            }
            Some((name.trim().to_string(), language.to_string()))
        })
        .collect();
    voices.dedup();
    if pocket_embedding().is_some() && pocket_helper().is_some() {
        voices.insert(0, (POCKET_VOICE.to_owned(), "en_US".to_owned()));
    }
    voices.sort_by_key(|(name, _)| {
        ["Samantha (English (US))", "Aman", "Tara", "Daniel"]
            .iter()
            .position(|preferred| name == preferred)
            .unwrap_or(usize::MAX)
    });
    voices
}

fn preferred_voice(voices: &[(String, String)]) -> String {
    voices
        .iter()
        .find(|(name, _)| name == "Samantha (English (US))" || name == "Samantha")
        .or_else(|| voices.iter().find(|(name, _)| name == "Aman"))
        .or_else(|| voices.iter().find(|(_, language)| language == "en_US"))
        .or_else(|| {
            if cfg!(target_os = "windows") {
                voices.first()
            } else {
                None
            }
        })
        .map(|(name, _)| name.clone())
        .unwrap_or_default()
}

pub fn request_repaint(ctx: &egui::Context, voice: &Voice) {
    if voice.busy() {
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    #[test]
    #[cfg(target_os = "macos")]
    fn selected_text_is_staged_privately_and_removed_on_stop() {
        let mut narration = Narration::default();
        narration.start_text("  A selected paragraph.  ", "Samantha", 190);
        let path = narration
            .preparing
            .take()
            .expect("prepared")
            .try_recv()
            .expect("text path")
            .expect("private file");
        assert_eq!(
            fs::read_to_string(&path).expect("text"),
            "A selected paragraph."
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).expect("metadata").permissions().mode() & 0o777,
                0o600
            );
        }
        narration.text_path = Some(path.clone());
        narration.stop();
        assert!(!path.exists());
    }

    #[test]
    fn normal_system_voice_wins_over_alphabetical_effect_voice() {
        let voices = vec![
            ("Albert".into(), "en_US".into()),
            ("Samantha (English (US))".into(), "en_US".into()),
            ("Aman".into(), "en_IN".into()),
        ];
        assert_eq!(preferred_voice(&voices), "Samantha (English (US))");
    }
    #[test]
    #[cfg(target_os = "macos")]
    fn narration_rate_is_clamped() {
        let mut narration = Narration::default();
        narration.start_text("A test sentence.", "Samantha (English (US))", 300);
        assert_eq!(narration.rate_wpm, 260);
        narration.stop();
    }

    #[test]
    #[cfg(not(any(target_os = "macos", target_os = "android")))]
    fn unsupported_platform_rejects_speech_before_staging_or_starting_helpers() {
        let mut voice = Voice::default();
        if !narration_supported() {
            assert!(voice.voices.is_empty());
            voice
                .narration
                .start_text("Synthetic test text", "saved voice", 190);
            assert_eq!(voice.narration.status, narration_unavailable_reason());
            assert!(!voice.narration.busy());
            assert!(voice.narration.text_path.is_none());
        }
        if !supported() {
            assert_eq!(
                voice.start_dictation(Workspace::Writer, None),
                Err(unavailable_reason().into())
            );
        }
        assert!(!voice.recording());
    }
    #[test]
    fn phone_narration_reads_only_current_page_while_desktop_continues() {
        assert_eq!(
            narration_pages(7, 400, true)
                .expect("valid page range")
                .collect::<Vec<_>>(),
            vec![7]
        );
        assert_eq!(
            narration_pages(7, 10, false)
                .expect("valid page range")
                .collect::<Vec<_>>(),
            vec![7, 8, 9]
        );
        assert_eq!(
            narration_pages(399, 400, true)
                .expect("valid page range")
                .collect::<Vec<_>>(),
            vec![399]
        );
        assert!(narration_pages(400, 400, true).is_err());
        assert!(narration_pages(0, 0, false).is_err());
    }

    #[test]
    fn blank_pdf_text_is_not_narrated() {
        let mut engine = pdfcraft_engine::Session::new();
        let bytes = engine.create_from_text("empty", " ").expect("pdf");
        let id = engine.open("empty", None, bytes, None).expect("open");
        let source = engine
            .docs()
            .iter()
            .find(|doc| doc.id == id)
            .expect("doc")
            .export_source();
        let cancelled = AtomicBool::new(false);
        let result = extract_text(source, 0, &cancelled);
        assert!(result.is_err());
    }
    #[test]
    fn extracts_current_pdf_text_for_offline_narration() {
        let mut engine = pdfcraft_engine::Session::new();
        let bytes = engine
            .create_from_text("book", "The lantern was left beside the door.")
            .expect("pdf");
        let id = engine.open("book", None, bytes, None).expect("open");
        let source = engine
            .docs()
            .iter()
            .find(|doc| doc.id == id)
            .expect("doc")
            .export_source();
        let path = extract_text(source, 0, &AtomicBool::new(false)).expect("extract");
        let text = fs::read_to_string(&path).expect("read");
        let _ = fs::remove_file(path);
        assert!(text.contains("lantern was left"), "{text}");
    }
}
