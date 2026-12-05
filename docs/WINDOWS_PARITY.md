# Windows parity acceptance

Windows 0.9.2/build 70 has an Inno Setup installer and a portable x64 ZIP. The
actual per-user installation was checked against the package, then exercised
through its explicit authenticated application-control interface. This is a
usable core desktop candidate with the limitations below, not complete Mac
feature parity. Source and output remain in Downloads. Custom Clipboard History
is excluded on Windows by request; Android USB transfer remains Mac-only.

See the [delivery receipt](validation/windows-0.9.2.json) for exact source,
artifact hashes, changed files, test commands and local evidence paths.

| Area | Implemented and tested | Limits / remaining acceptance |
| --- | --- | --- |
| Native x64 app | MSVC release build; installed rendering; Home and Settings light/dark screenshots | Native picker, physical keyboard and Explorer interaction need manual acceptance |
| Reader / PDF Tools | Source, office, image, media and archive routing; PDF rotate/save/reopen; inactive dirty-document close guard; page-layout regression | Broader PDF forms/attachments and printing not revalidated |
| Writer / Sheets / Slides | DOCX/XLSX/PPTX edit/save/reopen; work retention; CJK ruby; TEXTSPLIT dynamic array; legacy PowerPoint; slideshow start/end | Physical keyboard/IME and multiple displays pending |
| Images | Non-destructive opening; generated composition/export and reopen; original unchanged | RAW cameras and color-managed printing pending |
| Whiteboard | Objects persist across two native launches; library rendered; stale object counter repaired on actual save | Physical drawing, transform handles and export interaction not revalidated |
| Compress | Five production tests passed: smaller new Office/image/audio/video copies, valid formats, unique duplicate names, unchanged originals, executable discovery | Native queue interaction and cancellation not revalidated |
| Video | Installed basic/full suites passed: preview/pause, trim, reorder, transition, title, split/delete, mixed audio, MP4/M4A, reset, source integrity | Broader codecs pending; repeated-close RSS stayed 173.9 MiB on this fixture |
| English OCR | Bundled OCRS models loaded; image-only scan saved with invisible searchable text; original unchanged | Exact-text acceptance failed: GARDEN LANTERN gained a spurious K in blank pixels; accuracy issue open |
| System narration | Installed SAPI voices detected; helper enumeration, WAV generation and invalid-input checks passed; Voice settings rendered | Audible playback, app Preview/Stop and actual selection need manual acceptance |
| In-app dictation | Windows recorder adapter; pinned multilingual Whisper; installed direct/supervised English file transcription passed | No microphone opened; recording, app insertion and other languages unverified |
| Global dictation | Explicit opt-in; eleven synthetic focus/identity/lifecycle cases; legacy preferences cannot enable capture; installed CPU selection verified | Live hold/release, microphone, focus changes and target insertion pending |
| Clipboard History | Custom Windows helper/category/package inclusion removed; built-in Windows history is used separately | Ordinary cross-app copy/paste not revalidated |
| Global Reader / read-aloud | Separate Actions helper without clipboard APIs; 13 helper checks, registration/conflict/release, EOF/parent cleanup,4 Rust/policy and 6 recovery/idle cases passed | Physical shortcut dispatch and accessible user selection pending |
| LaTeX | Installed offline compile: relative include, math/table/PNG, PDF preview/replacement, bounded diagnostics, cancellation/cleanup, unchanged source | Native Save PDF dialog and more TeX packages pending; invalid-input diagnostic also contains a Fontconfig warning |
| LaTeX isolation | Capability-free AppContainer; staged read-only inputs; outside-read, original-write, network, junction, cancellation and seven offline PDF probes passed | No network capability or automatic package downloads |
| Ask Polymath | Windows one-shot helper/provisioning and synthetic protocol/lifecycle checks implemented | Blocked: two failed runtime/model transfer approaches; no verified runtime/model or real inference bundled |
| Neural/custom voices / audiobook | Provisioning provenance and public model hashes recorded | Blocked: Lux codec licensing, Piper source/data verification, private Raphael embedding; no distributable neural runtime accepted |
| Installer | Real Inno compile/install exit 0; 116 installed payload files match ZIP; Start Menu shortcut and HKCU uninstall verified; optional tasks unselected | Unsigned; Inno does not establish Defender/SmartScreen publisher trust |

The installed speech supervisor chose guarded AVX2 on this host and honored a
baseline override. The same public 11-second English recording took 4.141 seconds
directly with AVX2 and 4.328 seconds through the automatic supervisor. Baseline runs
took 40.359 and 39.515 seconds. All four transcripts matched; owned temporary
audio/journal/profile cleanup and source integrity passed. Unsupported-CPU
selection was simulated, not tested on a second CPU.

Normal launches must start no server or model downloads. Control requires an
explicit authenticated loopback endpoint. QA uses synthetic files and isolated
profiles and must not capture the owner's clipboard or microphone.

The installed launch suite passed a real spaces-path file argument. Three
ordinary-launch snapshots found no owned TCP listener, discovery file, recorder
or dictation process. A separate explicit-control launch positively observed
only its loopback listener, confirmed the exact source path and default global
dictation off, then closed with exit 0 and background:false. The endpoint,
Actions helper and invisible Windows console host were removed/reaped. The
ordinary fixture terminated only its own process; physical title-bar close was
not injected. Both private profiles were removed and the source was unchanged.

The Computer Use skill's required node_repl entry point is unavailable in this
session; plugin discovery found no Windows desktop-input driver. Application
control and renderer screenshots are distinct from OS-input acceptance. Native
picker, microphone and physical hotkeys remain explicitly untested.

The OCR failure is retained without weakening the exact-word assertion.
Inspection confirmed K is a real saved text operator over uniformly white
pixels, and source/saved image rasters match. This is not a PDF parser error.
Shared OCR accuracy is a follow-up that must preserve the reproducible upstream
source/patch workflow and other platforms.
