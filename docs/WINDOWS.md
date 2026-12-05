# Polymath for Windows

The Windows desktop app uses egui and a native x64 MSVC build. Inno Setup 6
creates the per-user installer. See [the progress log](CODEX_PROGRESS.md) and
[parity checklist](WINDOWS_PARITY.md) for validation results and remaining limits.

## Build on Windows

Keep the `polymath` checkout in its current folder. The engine and framework
checkouts go beside it as described in the [reconstruction guide](../upstream/README.md).
You need Git, Python 3.11 or newer, and rustup with the repository's pinned Rust
1.95.0 toolchain. In Visual Studio Installer, install **Desktop development with
C++** with the x64/x86 MSVC tools, a Windows SDK, and **C++ CMake tools for
Windows**. The build script can also use a CMake already on `PATH`.

From a 64-bit PowerShell session in the Polymath checkout, use the command that
matches your milestone.

```powershell
# First-time source reconstruction. Omit if the pinned siblings are already present.
python .\packaging\bootstrap-upstreams.py `
  --repo reader --repo writer --repo sheets --repo slides --repo lightcraft `
  --repo framework/craft-libs --repo framework/craft-libs-legacy `
  --repo framework/egui --repo framework/craft-i18n --repo framework/winit
rustup target add x86_64-pc-windows-msvc

# Verify compilation without linking an executable.
.\packaging\windows-build.ps1 -CheckOnly

# Build the optimized development candidate.
.\packaging\windows-build.ps1

# Prepare public OCR / speech inputs explicitly (network access on first run).
python .\packaging\bootstrap-upstreams.py --repo speech-engine
python .\packaging\windows-ocr-assets.py
python .\packaging\windows-dictation-assets.py
.\packaging\windows-whisper-build.ps1
python .\packaging\windows-latex-runtime.py prepare

# Build and package the currently available Windows features.
# Local AI provisioning is blocked; this flag records that omission explicitly.
.\packaging\windows-build.ps1 -Package -AllowUnavailableAI

# Compile the verified package into a per-user Inno Setup installer.
.\packaging\windows-installer.ps1 -PackageZip .\dist\windows\Polymath-Windows-x64.zip
```

Use `-Configuration Debug` for a debug build. The script runs one Cargo job and
uses `target\windows-native` in the checkout by default. Set `CARGO_TARGET_DIR`
before invoking the script to use another build cache. Compiler settings apply
only during the script. The default release invocation writes
`target\windows-native\x86_64-pc-windows-msvc\release\polymath.exe`.

The optional ZIP is `dist\windows\Polymath-Windows-x64.zip`. Packaging checks
that the executable is x64, records its DLL imports, copies any required x64
Visual C++ runtime DLLs from the Visual Studio redistribution directory, and
includes project and dependency notices under `licenses\`. It verifies the ZIP
before replacing an earlier copy. A final `WINDOWS-RUNTIME.json` records the
size and SHA-256 of every packaged file except the receipt itself. The Inno
wrapper rejects incomplete receipts, unexpected files, and any hash mismatch.
It requires Inno Setup 6; its output is
`dist\windows\Polymath-Setup-0.9.2-x64.exe`. The package and installer are unsigned.
An installer does not establish code-signing trust or guarantee antivirus acceptance.

The [MinGW cross-build script](../packaging/windows-build.sh) remains available
for macOS builders. It targets Windows GNU and uses the same ZIP output path.

## Launch and verify

For the packaged build, extract the whole `Polymath` folder and open
`Polymath.exe`. Keep any supplied DLLs beside it. Before distributing a Windows
build, launch it on Windows and exercise graphics, the native file picker,
ordinary clipboard copy and paste, and document open, edit, save, and reopen.

The synthetic document smoke test also runs on Windows. It uses an explicit
agent-enabled test instance with isolated application data and does not attach
to an ordinary app window. From the checkout:

```powershell
python -m venv .toolchains\windows-qa
.\.toolchains\windows-qa\Scripts\python.exe -m pip install reportlab python-docx openpyxl python-pptx Pillow
$env:POLYMATH_QA_BINARY = (Resolve-Path target\windows-native\x86_64-pc-windows-msvc\release\polymath.exe).Path
.\.toolchains\windows-qa\Scripts\python.exe tests\native_smoke.py
Remove-Item Env:\POLYMATH_QA_BINARY
```

Generated screenshots and synthetic documents stay in `target\native-qa`.
The test covers authenticated control, light/dark rendering, preview routing,
editing, workspace retention, unsaved-work protection, saving and reopening.
It does not verify a real native file-picker interaction or ordinary clipboard
copy/paste; those require separate checks.

Reader previews supported files. Choose **Edit** to enter Writer, Sheets,
Slides, or Images. PDF Tools, Whiteboard, and Compress are also included.

Preferences and recovery use `%LOCALAPPDATA%\Polymath`. Set `POLYMATH_DATA_DIR`
to a separate folder for isolated testing. Normal launches start no control
server.

## Optional features

Video editing and media compression require `ffmpeg.exe` and `ffprobe.exe`
available on `PATH` where those tools are used. Windows narration uses installed
system voices. In-app dictation uses the bundled CPU Whisper runtime and model.
Compatible processors use an AVX2 build after a native CPU/OS feature check;
other systems use the portable baseline. A missing or unsuccessful probe keeps
the baseline selected. Both builds use the same verified multilingual model;
global dictation requires an explicit Windows opt-in. Global Open Reader and
selected-text read-aloud use a separate hotkey helper with no clipboard access.
Read-aloud defaults to Ctrl+Alt+Shift+R and requires an accessible text selection;
press the same shortcut again to stop narration. Reader keeps Ctrl+R inside the
app; choose an available multi-modifier shortcut in Settings for global use.
OCR uses bundled verified
English OCRS models. LaTeX uses a bundled offline Tectonic runtime inside a
capability-free AppContainer, with project inputs copied into a private job.
No normal launch downloads models or starts a control server.

Custom Clipboard History and Android USB file transfer remain macOS-only.
Windows users can use the built-in clipboard history. Ordinary editor copy and
paste remain available.

Local AI is implemented at the helper boundary but its runtime/model transfers
failed; no real inference has passed. `-AllowUnavailableAI` packages this absence
explicitly and leaves the feature unavailable. Neural/custom voices and audiobook
generation are also unavailable: required model provenance, redistribution
inputs, and native inference acceptance are incomplete. System narration does
not depend on those engines. Optional Chinese and Japanese craft-font assets
are not provisioned by this workflow. Consult [the parity checklist](WINDOWS_PARITY.md)
for the distinction between helper tests and application acceptance.
