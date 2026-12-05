//! Explicit offline LaTeX compilation. The source tree is read-only; output is temporary.
use serde_json::{Value, json};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[cfg(not(target_os = "windows"))]
const MAX_SOURCE: u64 = 16 * 1024 * 1024;
const MAX_PDF: u64 = 64 * 1024 * 1024;
const MAX_WORK_MIB: u64 = if cfg!(target_os = "windows") {
    256
} else {
    128
};
const MAX_WORK: u64 = MAX_WORK_MIB * 1024 * 1024;
const MAX_LOG: u64 = 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(120);

pub(crate) fn is_source(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "tex" | "latex" | "ltx"))
}

#[derive(Debug)]
pub(crate) struct CompiledPdf {
    pub source: PathBuf,
    pub pdf: Vec<u8>,
    pub log: String,
}

struct Job {
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Result<CompiledPdf, String>>,
    worker: Option<JoinHandle<()>>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Default)]
pub(crate) struct Compiler {
    job: Option<Job>,
    source: Option<PathBuf>,
    state: String,
    log: String,
}
impl Compiler {
    pub fn running(&self) -> bool {
        self.job.is_some()
    }
    pub fn source_path(&self) -> Option<&Path> {
        self.source.as_deref()
    }
    pub fn start(&mut self, path: &Path, ctx: &egui::Context) -> Result<(), String> {
        if self.running() {
            return Err(
                "A LaTeX build is already running. Cancel it or wait for it to finish.".into(),
            );
        }
        if !cfg!(any(target_os = "macos", target_os = "windows")) {
            return Err("LaTeX compilation is available in Polymath for Mac and Windows. You can read the source or open an already compiled PDF here.".into());
        }
        validate_source(path)?;
        let runtime = runtime_root()?;
        let source = path.to_owned();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let wake = ctx.clone();
        let (tx, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("Polymath LaTeX".into())
            .spawn(move || {
                let result = compile(&source, &runtime, &worker_cancel, TIMEOUT);
                let _ = tx.send(result);
                wake.request_repaint();
            })
            .map_err(|e| format!("Could not start the LaTeX worker: {e}"))?;
        self.source = Some(path.to_owned());
        self.state = "compiling".into();
        self.log.clear();
        self.job = Some(Job {
            cancel,
            receiver,
            worker: Some(worker),
        });
        Ok(())
    }
    pub fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
            self.state = "cancelling".into();
        }
    }
    pub fn poll(&mut self) -> Option<Result<CompiledPdf, String>> {
        let result = match self.job.as_ref()?.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("The LaTeX worker stopped unexpectedly.".into())
            }
        };
        self.job = None;
        match &result {
            Ok(pdf) => {
                self.state = "ready".into();
                self.log = pdf.log.clone();
            }
            Err(error) => {
                self.state = "failed".into();
                self.log = error.clone();
            }
        }
        Some(result)
    }
    pub fn inspect(&self) -> Value {
        json!({"available": cfg!(any(target_os = "macos", target_os = "windows")) && runtime_root().is_ok(),
            "running": self.running(), "state": if self.state.is_empty() { "idle" } else { &self.state },
            "source": self.source, "log": self.log})
    }
}

fn validate_source(path: &Path) -> Result<PathBuf, String> {
    if !is_source(path) {
        return Err("Choose a .tex, .latex or .ltx source file.".into());
    }
    #[cfg(target_os = "windows")]
    return windows_drive_candidate(path);
    #[cfg(not(target_os = "windows"))]
    {
        let input = path
            .canonicalize()
            .map_err(|e| format!("Could not open LaTeX source: {e}"))?;
        let meta = fs::symlink_metadata(&input).map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > MAX_SOURCE {
            return Err("LaTeX source must be a regular file no larger than 16 MB.".into());
        }
        Ok(input)
    }
}

#[cfg(target_os = "windows")]
fn windows_drive_candidate(path: &Path) -> Result<PathBuf, String> {
    use std::path::{Component, Prefix};
    let drive = |candidate: &Path| match candidate.components().next() {
        Some(Component::Prefix(prefix)) => Some(matches!(
            prefix.kind(),
            Prefix::Disk(_) | Prefix::VerbatimDisk(_)
        )),
        _ => None,
    };
    let local_drive = "LaTeX requires a local fixed drive path.";
    if drive(path) == Some(false) {
        return Err(local_drive.into());
    }
    let absolute =
        std::path::absolute(path).map_err(|e| format!("Invalid Windows LaTeX path: {e}"))?;
    if drive(&absolute) == Some(true) && absolute.is_absolute() {
        Ok(absolute)
    } else {
        Err(local_drive.into())
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn ensure_local_source(path: &Path) -> Result<(), String> {
    check_windows_path("--validate-source", &validate_source(path)?)
}

#[cfg(target_os = "windows")]
fn check_windows_path(mode: &str, path: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let output = Command::new(sandbox_helper()?)
        .creation_flags(CREATE_NO_WINDOW)
        .arg(mode)
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("Could not check the local LaTeX path: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let detail = String::from_utf8_lossy(&output.stderr);
    let detail = detail.trim();
    if detail.is_empty() {
        Err("Windows could not validate the local LaTeX path.".into())
    } else {
        Err(detail.to_owned())
    }
}

#[cfg(not(target_os = "windows"))]
fn runtime_root() -> Result<PathBuf, String> {
    let mut candidates = Vec::new();
    if let Some(path) = std::env::var_os("POLYMATH_TECTONIC_RUNTIME") {
        candidates.push(PathBuf::from(path));
    } else {
        if let Ok(exe) = std::env::current_exe()
            && let Some(contents) = exe.parent().and_then(Path::parent)
        {
            candidates.push(contents.join("Resources/tectonic"));
        }
        candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../installers/tectonic"));
    }
    candidates.into_iter().find(|path| compiler_binary(path).is_some() && path.join("resources.zip").is_file())
        .and_then(|path| path.canonicalize().ok())
        .ok_or_else(|| "The local LaTeX compiler is missing. Use the Polymath Mac build with its bundled LaTeX runtime.".into())
}

#[cfg(target_os = "windows")]
fn runtime_root() -> Result<PathBuf, String> {
    static RUNTIME: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            let path = std::env::var_os("POLYMATH_TECTONIC_RUNTIME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::current_exe()
                        .ok()
                        .and_then(|exe| exe.parent().map(|path| path.join("latex")))
                })
                .ok_or("This installation is missing the Windows LaTeX runtime.")?;
            let runtime = windows_drive_candidate(&path)?;
            check_windows_path("--validate-runtime", &runtime)
                .map_err(|error| format!("Windows LaTeX runtime unavailable. {error}"))?;
            Ok(runtime)
        })
        .clone()
}

#[cfg(target_os = "windows")]
fn sandbox_helper() -> Result<PathBuf, String> {
    const NAME: &str = "PolymathWindowsSandbox.exe";
    std::env::var_os("POLYMATH_WINDOWS_HELPER_DIR")
        .map(|directory| PathBuf::from(directory).join(NAME))
        .and_then(|path| windows_drive_candidate(&path).ok())
        .filter(|path| path.is_file())
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name(NAME))
                .and_then(|path| windows_drive_candidate(&path).ok())
                .filter(|path| path.is_file())
        })
        .ok_or_else(|| "This installation is missing the Windows LaTeX sandbox helper.".into())
}

pub(crate) fn unavailable_reason() -> Option<String> {
    #[cfg(target_os = "windows")]
    return runtime_root().err();
    #[cfg(not(target_os = "windows"))]
    (!cfg!(target_os = "macos"))
        .then(|| "LaTeX compilation is available in Polymath for Mac and Windows.".into())
}

#[cfg(not(target_os = "windows"))]
fn compiler_binary(runtime: &Path) -> Option<PathBuf> {
    let local = runtime.join("tectonic");
    if local.is_file() {
        return local.canonicalize().ok();
    }
    let packaged = runtime.parent()?.parent()?.join("MacOS/PolymathTectonic");
    packaged
        .is_file()
        .then(|| packaged.canonicalize().ok())
        .flatten()
}

struct WorkDir(PathBuf);
impl WorkDir {
    #[cfg(any(not(target_os = "windows"), test))]
    fn create() -> Result<Self, String> {
        Self::create_in(&std::env::temp_dir())
    }

    fn create_in(parent: &Path) -> Result<Self, String> {
        let mut random = [0_u8; 16];
        getrandom::fill(&mut random).map_err(|e| format!("Could not create a LaTeX job: {e}"))?;
        let suffix: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let path = parent.join(format!("polymath-latex-{suffix}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&path)
                .map_err(|e| e.to_string())?;
        }
        #[cfg(not(unix))]
        fs::create_dir(&path).map_err(|e| e.to_string())?;
        match path.canonicalize() {
            Ok(path) => Ok(Self(path)),
            Err(e) => {
                let _ = fs::remove_dir(&path);
                Err(e.to_string())
            }
        }
    }
}
impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// A compiler may read project-relative images/includes and its public TeX resources,
// but cannot read other personal folders, write source files or contact a network.
#[cfg(target_os = "macos")]
const SANDBOX: &str = r#"(version 1)
(deny default)
(allow process-exec (literal (param "COMPILER")))
(allow process-fork)
(allow signal (target self))
(allow sysctl-read)
(allow mach-lookup)
(allow file-read-metadata)
(allow file-read* (literal "/") (subpath "/System") (subpath "/usr/lib") (subpath "/usr/share")
 (subpath "/Library/Fonts") (subpath "/Library/Apple")
 (subpath "/private/var/db/dyld") (subpath "/dev")
 (literal (param "COMPILER")) (subpath (param "PROJECT")) (subpath (param "RUNTIME")) (subpath (param "WORK")))
(allow file-write* (subpath (param "WORK")) (literal "/dev/null"))
"#;

fn compile(
    source: &Path,
    runtime: &Path,
    cancel: &AtomicBool,
    timeout: Duration,
) -> Result<CompiledPdf, String> {
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = (source, runtime, cancel, timeout);
        Err("LaTeX compilation is available in Polymath for Mac and Windows.".into())
    }
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        use std::process::{Command, Stdio};
        let input = validate_source(source)?;
        if cfg!(target_os = "windows") && cancel.load(Ordering::Relaxed) {
            return Err("LaTeX compilation cancelled.".into());
        }
        let stem = input
            .file_stem()
            .ok_or("The LaTeX source has no filename")?;
        #[cfg(target_os = "macos")]
        let work = WorkDir::create()?;
        #[cfg(target_os = "windows")]
        let work = {
            let temp = windows_drive_candidate(&std::env::temp_dir())?;
            check_windows_path("--validate-directory", &temp)?;
            WorkDir::create_in(&temp)?
        };
        let output = work.0.join("output");
        let log_path = work.0.join("compiler.log");
        let log = fs::File::create(&log_path).map_err(|e| e.to_string())?;
        let stderr = log.try_clone().map_err(|e| e.to_string())?;
        #[cfg(target_os = "macos")]
        let mut command = {
            let parent = input
                .parent()
                .ok_or("The LaTeX source has no parent folder")?;
            fs::create_dir(&output).map_err(|e| e.to_string())?;
            let binary =
                compiler_binary(runtime).ok_or("The LaTeX compiler executable is missing")?;
            let mut command = Command::new("/usr/bin/sandbox-exec");
            for (key, path) in [
                ("PROJECT", parent),
                ("RUNTIME", runtime),
                ("WORK", &work.0),
                ("COMPILER", &binary),
            ] {
                command.arg("-D").arg(format!("{key}={}", path.display()));
            }
            command
                .args(["-p", SANDBOX])
                .arg(&binary)
                .args([
                    "--untrusted",
                    "--only-cached",
                    "--color",
                    "never",
                    "--keep-logs",
                    "--bundle",
                ])
                .arg(runtime.join("resources.zip"))
                .arg("--outdir")
                .arg(&output)
                .arg(&input)
                .current_dir(parent)
                .env_clear()
                .env("HOME", &work.0)
                .env("TMPDIR", &work.0)
                .env("PATH", "/usr/bin:/bin")
                .env("LANG", "en_US.UTF-8")
                .env("TECTONIC_CACHE_DIR", work.0.join("cache"))
                .env("TECTONIC_UNTRUSTED_MODE", "1")
                .stdin(Stdio::null());
            command
        };
        #[cfg(target_os = "windows")]
        let mut command = {
            let mut command = Command::new(sandbox_helper()?);
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command
                .creation_flags(CREATE_NO_WINDOW)
                .args(["--compile", "--runtime"])
                .arg(runtime)
                .arg("--source")
                .arg(&input)
                .arg("--work")
                .arg(&work.0)
                .arg("--timeout")
                .arg(timeout.as_secs().clamp(1, TIMEOUT.as_secs()).to_string())
                .arg("--cancel-on-pipe-close")
                .stdin(Stdio::piped());
            command
        };
        command.stdout(Stdio::from(log)).stderr(Stdio::from(stderr));
        let mut child = command
            .spawn()
            .map_err(|e| format!("Could not start the local LaTeX compiler: {e}"))?;
        let started = Instant::now();
        let result = loop {
            let stop = if cancel.load(Ordering::Relaxed) {
                Some("LaTeX compilation cancelled.".to_owned())
            } else if started.elapsed() >= timeout {
                Some("LaTeX compilation exceeded the two-minute limit.".to_owned())
            } else if fs::metadata(&log_path).is_ok_and(|m| m.len() > MAX_LOG) {
                Some("LaTeX compiler output exceeded its limit.".to_owned())
            } else if !work_size_ok(&work.0) {
                Some(format!(
                    "LaTeX build files exceeded the {MAX_WORK_MIB} MB temporary-storage limit."
                ))
            } else {
                None
            };
            if let Some(reason) = stop {
                stop_child(&mut child);
                break Err(reason);
            }
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break Ok(()),
                Ok(Some(_)) => {
                    break Err("LaTeX compilation failed. Check the compiler output below.".into());
                }
                Ok(None) => thread::sleep(Duration::from_millis(50)),
                Err(e) => {
                    stop_child(&mut child);
                    break Err(format!("Could not monitor LaTeX: {e}"));
                }
            }
        };
        let log = read_log(&log_path);
        result.map_err(|reason| format!("{reason}\n\n{log}"))?;
        let mut filename = stem.to_os_string();
        filename.push(".pdf");
        let pdf_path = output.join(filename);
        #[cfg(target_os = "windows")]
        if windows_reparse_point(&fs::symlink_metadata(&output).map_err(|e| e.to_string())?) {
            return Err("LaTeX returned an invalid output folder.".into());
        }
        let meta = fs::symlink_metadata(&pdf_path)
            .map_err(|_| format!("LaTeX produced no PDF.\n\n{log}"))?;
        if !meta.is_file() || meta.len() > MAX_PDF {
            return Err("LaTeX output must be a PDF no larger than 64 MB.".into());
        }
        #[cfg(target_os = "windows")]
        if windows_reparse_point(&meta) {
            return Err("LaTeX returned an invalid PDF path.".into());
        }
        let mut pdf = Vec::new();
        fs::File::open(&pdf_path)
            .and_then(|file| file.take(MAX_PDF + 1).read_to_end(&mut pdf))
            .map_err(|e| format!("Could not read compiled PDF: {e}"))?;
        if pdf.len() as u64 > MAX_PDF {
            return Err("LaTeX output exceeds the 64 MB PDF limit.".into());
        }
        if !pdf.starts_with(b"%PDF-") {
            return Err("The compiler did not produce a valid PDF header.".into());
        }
        Ok(CompiledPdf {
            source: source.to_owned(),
            pdf,
            log,
        })
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn stop_child(child: &mut std::process::Child) {
    #[cfg(target_os = "windows")]
    {
        // Let the helper terminate its job and remove its profile before using a forced stop.
        drop(child.stdin.take());
        for _ in 0..40 {
            match child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => thread::sleep(Duration::from_millis(50)),
                Err(_) => break,
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(target_os = "windows")]
fn windows_reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn read_log(path: &Path) -> String {
    let mut bytes = Vec::new();
    if let Ok(file) = fs::File::open(path) {
        let _ = file.take(64 * 1024).read_to_end(&mut bytes);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn work_size_ok(path: &Path) -> bool {
    fn visit(path: &Path, bytes: &mut u64, files: &mut usize, depth: u8) -> bool {
        if depth > 12 {
            return false;
        }
        let Ok(entries) = fs::read_dir(path) else {
            return false;
        };
        for entry in entries {
            let Ok(entry) = entry else {
                return false;
            };
            let Ok(meta) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            #[cfg(target_os = "windows")]
            if windows_reparse_point(&meta) {
                return false;
            }
            *files += 1;
            *bytes = bytes.saturating_add(meta.len());
            if *files > 4096 || *bytes > MAX_WORK {
                return false;
            }
            if meta.is_dir() && !visit(&entry.path(), bytes, files, depth + 1) {
                return false;
            }
        }
        true
    }
    visit(path, &mut 0, &mut 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn latex_extensions_and_source_limits() {
        assert!(is_source(Path::new("paper.TEX")));
        assert!(is_source(Path::new("paper.latex")));
        assert!(!is_source(Path::new("paper.tex.sh")));
        #[cfg(not(target_os = "windows"))]
        {
            let work = WorkDir::create().unwrap();
            let file = work.0.join("paper.tex");
            fs::File::create(&file)
                .unwrap()
                .set_len(MAX_SOURCE + 1)
                .unwrap();
            assert!(validate_source(&file).unwrap_err().contains("16 MB"));
            assert!(validate_source(&work.0).is_err());
        }
        #[cfg(target_os = "windows")]
        {
            for path in [
                r"\\synthetic\share\paper.tex",
                r"\\?\UNC\synthetic\share\paper.tex",
                r"\\.\C:\paper.tex",
                r"\\?\GLOBALROOT\Device\paper.tex",
            ] {
                assert!(validate_source(Path::new(path)).is_err(), "{path}");
            }
            for path in [r"C:\synthetic\paper.tex", r"\\?\C:\synthetic\paper.tex"] {
                assert!(validate_source(Path::new(path)).is_ok(), "{path}");
            }
        }
    }
    #[test]
    fn latex_logs_and_temporary_files_are_bounded() {
        let work = WorkDir::create().unwrap();
        let path = work.0.clone();
        let log = path.join("large.log");
        fs::write(&log, vec![b'x'; 100_000]).unwrap();
        assert_eq!(read_log(&log).len(), 65_536);
        fs::File::create(path.join("too-large"))
            .unwrap()
            .set_len(MAX_WORK + 1)
            .unwrap();
        assert!(!work_size_ok(&path));
        drop(work);
        assert!(!path.exists());
    }
    #[test]
    #[cfg(target_os = "windows")]
    #[ignore = "requires the provisioned Windows sandbox helper and local LaTeX runtime"]
    fn windows_latex_compiles_dependencies_and_rejects_traversal() {
        let project = WorkDir::create().unwrap();
        let file = project.0.join("paper with spaces.tex");
        fs::write(project.0.join("chapter.tex"), "Synthetic included content.").unwrap();
        let original = r"\documentclass{article}\begin{document}\input{chapter}\end{document}";
        fs::write(&file, original).unwrap();

        let runtime = runtime_root().unwrap();
        ensure_local_source(&file).unwrap();
        let oversized = project.0.join("oversized.tex");
        fs::File::create(&oversized)
            .unwrap()
            .set_len(16 * 1024 * 1024 + 1)
            .unwrap();
        assert!(
            ensure_local_source(&oversized)
                .unwrap_err()
                .contains("16 MB")
        );
        fs::remove_file(oversized).unwrap();
        let cancel = AtomicBool::new(false);
        let result = compile(&file, &runtime, &cancel, TIMEOUT).unwrap();
        assert!(result.pdf.starts_with(b"%PDF-"));
        assert_eq!(fs::read_to_string(&file).unwrap(), original);
        assert_eq!(fs::read_dir(&project.0).unwrap().count(), 2);

        fs::write(
            &file,
            r"\documentclass{article}\begin{document}\input{../outside}\end{document}",
        )
        .unwrap();
        let error = compile(&file, &runtime, &cancel, TIMEOUT).unwrap_err();
        assert!(error.contains("relative file names"), "{error}");

        fs::write(
            &file,
            r"\documentclass{article}\begin{document}\undefinedsyntheticcommand\end{document}",
        )
        .unwrap();
        assert!(compile(&file, &runtime, &cancel, TIMEOUT).is_err());
        cancel.store(true, Ordering::Relaxed);
        assert!(
            compile(&file, &runtime, &cancel, TIMEOUT)
                .unwrap_err()
                .contains("cancelled")
        );
    }
    #[test]
    #[cfg(target_os = "macos")]
    #[ignore = "requires the provisioned local LaTeX runtime"]
    fn latex_runtime_compiles_includes_and_rejects_errors_and_external_reads() {
        let project = WorkDir::create().unwrap();
        let external = WorkDir::create().unwrap();
        let file = project.0.join("paper with spaces.tex");
        fs::write(project.0.join("chapter.tex"), "Included content.").unwrap();
        fs::write(&file, r"\documentclass{article}\usepackage{amsmath}\begin{document}\input{chapter} $\frac{a}{b}$\end{document}").unwrap();
        let before = fs::read(&file).unwrap();
        let runtime = runtime_root().unwrap();
        let cancel = AtomicBool::new(false);
        let result = compile(&file, &runtime, &cancel, TIMEOUT).unwrap();
        assert!(result.pdf.starts_with(b"%PDF-"));
        assert_eq!(fs::read(&file).unwrap(), before);
        assert_eq!(fs::read_dir(&project.0).unwrap().count(), 2);
        fs::write(
            &file,
            r"\documentclass{article}\begin{document}\notarealcommand\end{document}",
        )
        .unwrap();
        assert!(compile(&file, &runtime, &cancel, TIMEOUT).is_err());
        let secret = external.0.join("outside.tex");
        fs::write(&secret, "Outside project.").unwrap();
        fs::write(
            &file,
            format!(
                r"\documentclass{{article}}\begin{{document}}\input{{{}}}\end{{document}}",
                secret.display()
            ),
        )
        .unwrap();
        assert!(compile(&file, &runtime, &cancel, TIMEOUT).is_err());
        cancel.store(true, Ordering::Relaxed);
        assert!(
            compile(&file, &runtime, &cancel, TIMEOUT)
                .unwrap_err()
                .contains("cancelled")
        );
    }
}
