# Polymath guides

The project maintains separate **Polymath** (egui) and **Polymath GPUI** editions. On this Mac, `/Applications/Polymath.app` is present; the GPUI bundle is currently absent. These workspace guides describe egui unless stated otherwise; [GPUI migration status](GPUI_MIGRATION.md) tracks its remaining differences.

Each app combines the workspaces in one local macOS window. Home opens a workspace; the shared top bar returns to Home without closing the documents in other workspaces. **Open file** opens a read-only Reader tab first. Choose Edit to hand the original to its editor.

The [selected tool scope](tool-scope/README.md) supersedes the all-548 rollout:
**341 rejected, 10 kept, 197 pending**. The web selector hides rejected tools by
default; app tool entries follow the saved choices. Current source exposes
**67 Utilities, 27 Image tools, 21 Media tools, 15 PDF entries (13 runnable),
and one business generator**. Shared document operations and existing files
remain supported. Earlier 291/41/36-tool receipts are historical; 202/548 is no
longer the target. Four duplicate Utilities entries use their existing canonical
tools; see the [consolidation mappings](tool-scope/utility-consolidation.json).
Current delivery checks and limits are recorded in [Validation](VALIDATION.md).

For UI implementation and compatible egui libraries, see [Native UI stack](UI_STACK.md) and the [design guide](../DESIGN.md).
The [UI/UX Pro Max review](UI_UX_REVIEW.md) records the latest native-screen findings and fixes.

Feature guides also retain earlier implementation details. Tool availability follows the current selected scope above.

| Area | Guide | What it covers |
| --- | --- | --- |
| Home and Settings | [Home and Settings](HOME_AND_SETTINGS.md) | Library, chosen folders, theme, local access |
| Reader | [Reader](READER.md) | PDF, EPUB, office, Markdown, text and code previews; edit handoff |
| LaTeX | [LaTeX](LATEX.md) | Explicit offline macOS compilation, source/PDF preview and saving |
| Android files | [Android files](ANDROID_FILES.md) | Browse USB phone folders and copy individual files |
| Archives | [Archives](ARCHIVES.md) | Browse and extract ZIP, RAR and 7z files |
| PDF Tools | [PDF Tools](PDF_TOOLS.md) | 15 dedicated entries, 13 runnable; shared Reader operations retained |
| Utilities | [Utilities](UTILITIES.md) | 67 enabled utilities; library, sidebar, options and verification records |
| Generated images | [Generated assets](GENERATED_ASSETS.md) | CSS grain, background textures and placeholder images; native export acceptance pending |
| SVG workspaces | [SVG development status](SVG_WORKSPACES.md) | Viewer, inspector, optimizer and PNG conversion source workspaces; scoped verification and remaining release gates |
| Icon workspaces | [Icon development status](ICON_TOOLS.md) | Website favicons, ICO frames, letter/emoji icons and app PNG packages; integration and release checks pending |
| HTTP and cURL | [Request workspaces](REQUEST_WORKSPACES.md) | Shared request draft, explicit Send, source generation, response inspection and pending native acceptance |
| File utilities | [File workspaces](FILE_WORKSPACES.md) | Streaming inspection, comparison, folder summaries, hex previews and ZIP creation |
| Time workspaces | [Clocks, countdown and timing](TIME_WORKSPACES.md) | Time zones, relative dates, event countdown, retained Stopwatch/Timer/Pomodoro |
| YAML/JSON and SQL | [Structured formatters](STRUCTURED_FORMATTERS.md) | Native source formatting/conversion and exact copy/save checks |
| HTML/CSS source | [Formatters and minifiers](MARKUP_FORMATTERS.md) | Separate language drafts, explicit formatting, exact output and preservation limits |
| Identifiers and time | [Identifiers, regex and timestamps](DEVELOPER_IDS_TIME.md) | Local ID generation, JavaScript regex testing and timezone conversion |
| Developer workflows | [Git and Cron tools](DEVELOPER_WORKFLOWS.md) | Command reference, Gitignore templates and offline Cron schedule previews |
| QR and barcodes | [Code generators](CODE_GENERATORS.md) | Eight QR payload modes, five linear formats, native previews and SVG/PNG export |
| Developer references | [Reference desk](DEVELOPER_REFERENCES.md) | Offline ASCII, HTTP status/header and MIME lookup; bounded file-type inspection |
| Business documents | [Business documents](BUSINESS_DOCUMENTS.md) | One creation tool (Invoice); existing saved documents retain editing and export |
| Tool rollout | [Implementation and test tracker](TOOLS_PROGRESS.md) | Saved selection, current scope, historical inventory and test evidence |
| Build storage | [Build storage](BUILD_STORAGE.md) | Current internal Mac cache, disk limits and retained inactive SSD cache |
| OCR | [Local OCR](OCR.md) | On-demand English OCR and model choices for this Mac |
| Writer | [Writer](WRITER.md) | DOCX, Markdown and plain text editing and Save As |
| Sheets | [Sheets](SHEETS.md) | Spreadsheet and CSV editing |
| Slides | [Slides](SLIDES.md) | Presentation editing and export |
| Images | [Images](IMAGES.md) | Local photo library, non-destructive edits and 27 enabled tool presets |
| Media | [Media](MEDIA.md) | Local audio/video player, supported codecs and open-source options |
| Video editor | [Video editor](VIDEO_EDITOR.md) | Trim and arrange clips, manage audio, compress and export an MP4 |
| Media tools | [Media tools](MEDIA_TOOLS.md) | 21 enabled desktop tool entries; shared processing and timeline retained |
| Compress | [Compress](COMPRESSION.md) | Batch PDF, Office, image, audio and video compression |
| Whiteboard | [Whiteboard](WHITEBOARD.md) | Draw, handwrite, arrange shapes and notes, place images, and export SVG |
| Voice | [Voice](VOICE.md) | Dictation, Indian-language choices, PDF narration |
| Fast voice development | [Fast read-aloud development](FAST_VOICE.md) | Experimental native speech benchmarks, cloning dependency and release gates |
| Apple models | [Apple models](APPLE_MODELS.md) | On-device text assistance and PCC availability |
| Clipboard History | [Clipboard History](CLIPBOARD_HISTORY.md) | Global shortcut, pinned clips, search, privacy and Raycast migration limits |
| GPUI migration | [Migration plan and status](GPUI_MIGRATION.md) | Separate app, parity gates and known gaps |
| Releases | [Version and build numbers](RELEASES.md) | Version rollover, build numbers and release checks |

For coding tools, start with [CODEX.md](../CODEX.md) or the [shared Claude/Codex guide](USING_WITH_AGENTS.md). The [architecture](ARCHITECTURE.md) explains the combined process, the [validation record](VALIDATION.md) lists tested behavior and limits, and the [upstream feature check](UPSTREAM_STATUS.md) records additions in the original repositories. These guides describe Polymath's combined UI; each linked sibling repository retains its own deeper engine and command documentation.

- [Android phone interface](ANDROID.md): navigation, touch editing, file import/export and platform boundaries.
- [Windows package](WINDOWS.md): launching the portable egui build and platform limits.
- [Windows and Android builds](PLATFORM_BUILDS.md): local toolchains, artifact status and verification.
- [JellyKit inventory and gap plan](research/jellykit/README.md): all 548 tools, local/offline findings, per-tool Polymath source mapping and proposed Mac/Android rollout; research only.

- [PDF batch native receipt](testing/pdf-tools-batch-native-receipt.json): scoped Mac dialog, scrolling, date, extraction and lossless-export checks.

- [QR scanner](QR_SCANNER.md): local image and explicit camera scanning, bounds and verification scope.
