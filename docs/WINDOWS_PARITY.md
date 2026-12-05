# Windows parity acceptance

The user requested a usable Windows build comparable to the Mac edition, including
speech and local runtimes. The checkout stays in Downloads. Android USB file
transfer remains macOS-only by request. The user subsequently excluded custom
Clipboard History on Windows in favor of the built-in Windows feature. This checklist records evidence rather
than treating a successful compile as application acceptance.

| Area | Windows implementation | Current verification | Remaining acceptance |
| --- | --- | --- | --- |
| Native x64 app | MSVC build and validated portable ZIP script | Source/toolchain restored; cold release compiling | Launch final executable, inspect renderer, verify extracted package |
| Reader / PDF Tools | Shared engines, source/office/image/archive/media tabs | Existing Mac smoke adapted to Windows | Run native smoke, PDF editing/save, page navigation, source preservation |
| Writer / Sheets / Slides | Shared egui editors | Migration acceptance script available | DOCX/XLSX/PPTX round trips, calculations, CJK/ruby, slideshow exit and work retention |
| Images | Shared non-destructive editor | Native/migration suites available | Import, edit, export/composition, unchanged original |
| Whiteboard | Shared canvas and persistence | Existing GUI/unit tests available | Draw/transform/export and save/reopen on Windows |
| Compress | Shared PDF/Office/image/media compression | `.exe` discovery regression passed | Smaller copies, unchanged originals, duplicate naming, cancellation |
| Video | Shared timeline; Windows executable discovery and concat manifest fixes | Isolated real FFmpeg two-clip regression passed; full Mac suite ported | Run basic and full app video suites on candidate |
| English OCR | Native OCRS engine and pinned models | Both models and license verified; three cache tests passed | Bundle models and make scanned PDF searchable |
| System narration | Windows installed-voice helper and app adapter | Voice enumeration and silent PCM generation/rejection checks passed | PDF, selection, preview, Stop and cleanup in final app |
| In-app dictation | Windows recorder adapter plus pinned Whisper inputs | Recorder synthetic PCM tests passed; multilingual model verified | Build Whisper, actual local transcription, language/insertion/cleanup |
| Global dictation | Opt-in Windows hold-to-dictate helper with local Whisper | Eleven synthetic focus/identity/lifecycle checks passed; legacy preferences cannot opt in | Live hold/release, microphone, target insertion and review flow |
| Clipboard History | Use the built-in Windows feature; custom companion remains Mac-only | Custom Windows source and installer inclusion removed by user request | Ordinary editor copy/paste only |
| Global Reader / read-aloud shortcuts | Separate Windows Actions helper; explicit registered keys, UIA selection, no clipboard APIs | 13 helper checks, live registration/conflict/release and parent/EOF/quit lifecycle passed; four Rust/policy tests and six subprocess/idle-recovery cases passed | Live accessible selection, physical hotkey dispatch and narration playback |
| LaTeX | Bundled offline Tectonic, capability-free AppContainer, literal dependency staging | Seven offline PDFs; real include/style/PNG compile; outside read, source write, network, junction and process-tree probes passed | Final app source/PDF view, diagnostics, cancellation and native Save PDF |
| Ask Polymath | Windows one-shot llama helper, no normal-launch server | Synthetic protocol/lifecycle and two offline cache tests passed | Blocked: two failed runtime/model transfer approaches; no real inference |
| Neural/custom voices / audiobook | Provisioning provenance captured; unavailable in this candidate | Public model hashes verified; no end-to-end neural inference | Blocked: Lux codec licensing, Piper complete source/data verification, private Raphael embedding; no neural runtime bundled |
| Windows integration | Ctrl labels and platform availability corrected | Formatting checks passed | Native picker, cross-app clipboard, unsaved Alt+F4, Explorer open/relaunch |
| Installer | Inno Setup 6 per-user installer and complete package hash verifier | Actual ISCC directory/ZIP fixtures passed; tampered DLL/license/config, extra file and incomplete receipt rejected | Build, verify and install the real application candidate |

Runtime helpers are tested independently before they are enabled in the app.
Normal application launch must not start a server or download models. Explicit
provisioning commands prepare and verify public assets; packaging reuses verified
local inputs. Synthetic QA profiles must not capture the owner's clipboard or
microphone.

The Computer Use skill is installed, but its required `node_repl` entry point is
not exposed in this session. Plugin discovery did not find an available Windows
UI driver. Application control/rendering and egui interaction tests remain
available; OS picker and other desktop-input acceptance must remain separately
identified until exercised.

Windows LaTeX must retain the Mac build's read-only source and network boundary.
The Windows worker uses a capability-free AppContainer with project
inputs copied into a job directory. Outside-file, source-write, network and
cancellation probes passed independently; final app acceptance remains pending. See
[Microsoft's AppContainer implementation guidance](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer).
