//! Local speech input and PDF narration. No network service is started.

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

fn pocket_embedding() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("HOME")?)
        .join("Library/Application Support/Polymath/PocketTTS/samantha.safetensors");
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
    workspace: u64,
    focus: Option<u64>,
    stopping: bool,
    stage: DictationStage,
}

enum DictationStage {
    Recording { audio: PathBuf },
    Transcribing { audio: PathBuf, output: PathBuf },
}

pub struct DictationResult {
    pub text: String,
    pub workspace: u64,
    pub focus: Option<u64>,
}

pub struct Narration {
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
        self.preparing.is_some() || self.generating.is_some() || self.child.is_some()
    }

    pub fn start(&mut self, source: ExportSource, page: usize, voice: &str, rate_wpm: u32) {
        self.stop();
        self.cancelled = Arc::new(AtomicBool::new(false));
        self.voice = voice.to_string();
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
            } else {
                let _ = tx.send(result);
            }
        });
        self.preparing = Some(rx);
    }

    pub fn start_text(&mut self, text: &str, voice: &str, rate_wpm: u32) {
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
        let mut random = [0u8; 8];
        if let Err(error) = getrandom::fill(&mut random) {
            self.status = format!("Could not prepare narration: {error}");
            return;
        }
        let path = std::env::temp_dir().join(format!(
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
        self.voice = voice.to_owned();
        self.rate_wpm = rate_wpm.clamp(140, 260);
        self.status = "Preparing selected text…".into();
        self.selection_text = Some(text.to_owned());
        self.text_path = Some(path.clone());
        let (tx, rx) = mpsc::channel();
        let _ = tx.send(Ok(path));
        self.preparing = Some(rx);
    }

    pub fn poll(&mut self) {
        if let Some(result) = self.preparing.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.preparing = None;
            match result {
                Ok(path) => {
                    if self.voice == POCKET_VOICE {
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
                    } else if let Some(profile) = super::voicebox::profile_id(&self.voice) {
                        let (tx, rx) = mpsc::channel();
                        let profile = profile.to_owned();
                        let text = path.clone();
                        let cancelled = self.cancelled.clone();
                        self.text_path = Some(path);
                        self.generating = Some(rx);
                        self.status =
                            "Generating speech locally… Playback starts when audio is ready."
                                .into();
                        if let Err(error) = std::thread::Builder::new()
                            .name("voicebox-narration".into())
                            .spawn(move || {
                                let result = super::voicebox::generate(&text, &profile, &cancelled);
                                if cancelled.load(Ordering::Relaxed) {
                                    if let Ok(path) = result {
                                        let _ = fs::remove_file(path);
                                    }
                                } else {
                                    let _ = tx.send(result);
                                }
                            })
                        {
                            self.generating = None;
                            self.clean_text();
                            self.status =
                                format!("Could not start cloned-voice narration: {error}");
                        }
                    } else {
                        let mut child = Command::new("/usr/bin/say");
                        child
                            .arg("-v")
                            .arg(&self.voice)
                            .arg("-r")
                            .arg(self.rate_wpm.to_string())
                            .arg("-f")
                            .arg(&path);
                        match child.spawn() {
                            Ok(child) => {
                                self.child = Some(child);
                                self.text_path = Some(path);
                                self.status = format!("Reading with {}", self.voice);
                            }
                            Err(error) => {
                                let _ = fs::remove_file(path);
                                self.status = format!("Could not start narration: {error}");
                            }
                        }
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
            self.status = pocket_error.unwrap_or_else(|| {
                if result.success() {
                    "Finished reading"
                } else {
                    "Narration stopped"
                }
                .into()
            });
        }
    }

    pub fn stop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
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

fn extract_text(
    source: ExportSource,
    page: usize,
    cancelled: &AtomicBool,
) -> Result<PathBuf, String> {
    if page >= source.pages {
        return Err("This PDF page is unavailable.".into());
    }
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let path = std::env::temp_dir().join(format!(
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
        for index in page..source.pages {
            if cancelled.load(Ordering::Relaxed) {
                return Err("Narration cancelled".into());
            }
            let text = match exporter.text(index) {
                Ok(text) => text,
                Err(error) if error.contains("no text layer") => continue,
                Err(error) => return Err(error),
            };
            if !text.trim().is_empty() {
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
    pub voicebox: super::voicebox::Bridge,
    pub settings_read_aloud: bool,
    pub panel_open: bool,
    pub last_transcript: String,
    pub tts_text: String,
    pub notice: String,
}

impl Default for Voice {
    fn default() -> Self {
        let voices = installed_voices();
        let voice = preferred_voice(&voices);
        let preferences = std::env::var_os("HOME")
            .filter(|_| std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_none())
            .and_then(|home| {
                fs::read(
                    PathBuf::from(home)
                        .join("Library/Application Support/Polymath/preferences.json"),
                )
                .ok()
            })
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .unwrap_or_default();
        let voice = preferences["narration_voice"]
            .as_str()
            .filter(|v| !v.is_empty())
            .map(|v| {
                if v == "Samantha (Pocket Fast)" {
                    POCKET_VOICE.to_owned()
                } else {
                    v.to_owned()
                }
            })
            .unwrap_or(voice);
        let language = preferences["voice_language"]
            .as_str()
            .filter(|v| !v.is_empty())
            .unwrap_or("auto")
            .to_owned();
        let rate_wpm = preferences["narration_rate"]
            .as_u64()
            .unwrap_or(190)
            .clamp(140, 260) as u32;
        Self {
            dictation: None,
            narration: Narration::default(),
            language,
            voice,
            rate_wpm,
            voices,
            voicebox: super::voicebox::Bridge::default(),
            settings_read_aloud: true,
            panel_open: false,
            last_transcript: String::new(),
            tts_text: String::new(),
            notice: String::new(),
        }
    }
}

impl Voice {
    pub fn cancel_dictation(&mut self) {
        if let Some(mut dictation) = self.dictation.take() {
            let _ = dictation.child.kill();
            let _ = dictation.child.wait();
            match dictation.stage {
                DictationStage::Recording { audio } => {
                    let _ = fs::remove_file(audio);
                }
                DictationStage::Transcribing { audio, output } => {
                    let _ = fs::remove_file(audio);
                    let _ = fs::remove_file(transcript_path(&output));
                }
            }
            self.notice = "Dictation cancelled.".into();
        }
    }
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
    pub fn start_dictation(&mut self, workspace: u64, focus: Option<u64>) -> Result<(), String> {
        if self.dictation.is_some() {
            return Err("Dictation is already running.".into());
        }
        let helper = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("PolymathRecorder");
        if !helper.is_file() {
            return Err(
                "The local microphone helper is missing from this Polymath installation.".into(),
            );
        }
        let mut random = [0u8; 8];
        getrandom::fill(&mut random).map_err(|e| e.to_string())?;
        let audio = std::env::temp_dir().join(format!(
            "polymath-dictation-{}-{}.wav",
            std::process::id(),
            u64::from_le_bytes(random)
        ));
        let child = Command::new(helper)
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
            self.notice = "Transcribing on this Mac…".into();
        }
        Ok(())
    }
    pub fn poll(&mut self) -> Option<DictationResult> {
        self.narration.poll();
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
                if !audio.starts_with(std::env::temp_dir())
                    || !audio.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                        n.starts_with("polymath-dictation-") && n.ends_with(".wav")
                    })
                    || !audio.is_file()
                {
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
                let _ = fs::remove_file(audio);
                let _ = fs::remove_file(transcript_file);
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
                let _ = fs::remove_file(audio);
                self.notice = String::from_utf8_lossy(&output.stderr).trim().to_string();
                self.panel_open = true;
                None
            }
            (DictationStage::Transcribing { audio, output }, Err(error)) => {
                let _ = fs::remove_file(audio);
                let _ = fs::remove_file(transcript_path(&output));
                self.notice = format!("Local transcription failed: {error}");
                self.panel_open = true;
                None
            }
            (DictationStage::Recording { audio }, Err(error)) => {
                let _ = fs::remove_file(audio);
                self.notice = format!("Microphone recording failed: {error}");
                self.panel_open = true;
                None
            }
        }
    }
    fn start_transcription(
        &mut self,
        audio: PathBuf,
        workspace: u64,
        focus: Option<u64>,
    ) -> Result<(), String> {
        let executable = std::env::current_exe().map_err(|e| e.to_string())?;
        let whisper = executable.with_file_name("PolymathWhisper");
        let model = executable
            .parent()
            .and_then(|p| p.parent())
            .ok_or("Could not locate Polymath's bundled speech model")?
            .join("Resources/models/ggml-small-q5_1.bin");
        if !whisper.is_file() || !model.is_file() {
            let _ = fs::remove_file(audio);
            return Err(
                "The local Whisper model is missing from this Polymath installation.".into(),
            );
        }
        let output = audio.with_extension("transcript");
        let language = self.language.split('-').next().unwrap_or("en");
        let child = Command::new(whisper)
            .args([
                "-m",
                model.to_str().ok_or("Invalid speech model path")?,
                "-f",
                audio.to_str().ok_or("Invalid audio path")?,
                "-l",
                language,
                "-nt",
                "-np",
                "-otxt",
                "-of",
                output.to_str().ok_or("Invalid transcript path")?,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                let _ = fs::remove_file(&audio);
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

impl Drop for Voice {
    fn drop(&mut self) {
        if let Some(mut dictation) = self.dictation.take() {
            let _ = dictation.child.kill();
            let _ = dictation.child.wait();
            match dictation.stage {
                DictationStage::Recording { audio } => {
                    let _ = fs::remove_file(audio);
                }
                DictationStage::Transcribing { audio, output } => {
                    let _ = fs::remove_file(audio);
                    let _ = fs::remove_file(transcript_path(&output));
                }
            }
        }
    }
}

fn transcript_path(output: &std::path::Path) -> PathBuf {
    PathBuf::from(format!("{}.txt", output.display()))
}

fn installed_voices() -> Vec<(String, String)> {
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
        .map(|(name, _)| name.clone())
        .unwrap_or_default()
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    #[test]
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
        let mut narration = Narration::default();
        narration.start_text("A test sentence.", "Samantha (English (US))", 300);
        assert_eq!(narration.rate_wpm, 260);
        narration.stop();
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
