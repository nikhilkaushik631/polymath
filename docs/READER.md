# Reader

The compact PDF footer centers page navigation and zoom controls, shows `/ total` beside the page number, and groups history and rotation under **Reading options**. Controls remain accessible in narrow and split panes.

## Fullscreen reading

Choose **Fullscreen** in the PDF or EPUB header, or press **F11**, to hide reader controls. Mouse/trackpad scrolling and reading keys remain available. **Escape** restores the interface and EPUB Contents visibility. Settings and popups retain keyboard priority.

For presentation previews, **Full screen** (⌘L) fits and centers the current slide, with no neighboring slides or annotation toolbar. Arrow keys, Page Up/Down and the mouse wheel or trackpad move between slides. Escape restores the previous reading layout and zoom, keeping the slide you reached. PDF fullscreen retains its chosen reading layout. **Present** / F5 remains available for the Slides workspace's slide show.

Reader is for inspection. By default, press **Control+R** from any Mac app to reveal Polymath and switch to Reader while Polymath is running; change it in Settings → Shortcuts. **⌘1** remains an in-app alternative. Opening a file with Polymath from Finder also reveals the Reader window. Open a PDF, office file, Markdown/plain-text file or source code from Reader to keep it read-only. Markdown opens as a formatted page with headings, lists, code and tables; use the code icon beside Find to view its source. Searching switches to source so matches retain line numbers. **Read aloud** in the Markdown toolbar speaks the formatted document; right-click a paragraph to speak just that paragraph. For an exact selection in Markdown or another app, use the configurable key in Settings → Shortcuts. The Reader landing screen has a local file picker and recent items. Home's **Open file** opens supported files in Reader first; use the visible Edit action to open the original in its editor.

To listen on Mac, open a PDF or EPUB and click the headphones on the viewing page. Use **Pause** or **Resume** for Raphael and drag the player by its grip to reposition it. **Stop** ends narration and clears the reading highlight.

To compare open files, click the split icon at the right end of Reader's tab strip. A second, resizable pane opens with its own tab selector. Select a different tab there; the main tab strip controls the first pane. Selecting the second pane's file in the main strip swaps the two. The close icon in the second pane returns to one pane. PDFs, EPUB books, office previews, source, images, audio, video and archives can be shown together; each pane keeps its own viewer position while open.

PDFs use the native PDF viewer. Word documents, spreadsheets/CSV and presentations are rendered locally into an in-memory PDF preview; the original file is not changed by previewing. Spreadsheet previews show cell borders and row/column headings on every sheet, even when the workbook's print settings hide them. The visible **Edit in Writer**, **Edit in Sheets** or **Edit in Slides** action opens the original in its editor. Presentation previews also offer **Present**: F5 starts from the first slide, Shift+F5 from the current preview page, and Escape ends the full-screen show. For Markdown and `.txt`, **Edit in Writer** uses the same text editor. Conversion may differ from the editable layout, so use the corresponding editor to check final formatting.

Office preview conversion runs on one background worker, with an Opening indicator;
repeated requests for the same pending file share one job. You can switch workspaces
while it runs. Presentation previews use a 96 dpi screen raster with the exporter's
selectable text layer; Slides' print/export quality is unchanged. Local development
builds optimize the CPU raster dependencies so a small deck does not spend minutes
in unoptimized SIMD loops.

EPUB books open in their own read-only Reader tabs. **Contents**, **Previous** and **Next** navigate chapters; **Text size** adjusts the reflowed page. EPUB 2 NCX and EPUB 3 navigation documents supply chapter names. Basic headings, emphasis, lists and local raster images are supported. The original book is never rewritten. This is a simplified reading view: publisher CSS, fixed-layout SVG chapters, interactive content, audio overlays and inline link navigation are not supported. DRM-encrypted chapters show an explanation. Reading state remains in the open tab; it is not yet restored after quitting. External images, scripts and network resources are never loaded. The parser uses the [EPUB package/spine structure](https://www.w3.org/TR/epub-33/).

EPUB prose fills the reading area with small margins; zoom changes text size and reflows within the same page width. Mouse-wheel and two-finger trackpad scrolling work over the text and page margins. Covers remain fitted inside the reading area. **− / +** and the percentage menu zoom from 50% to 300%; trackpad pinch also zooms over the page. **Fit to page** resets zoom to 100%, fits illustrations inside the viewport and reflows text at the selected text size. Enlarged covers can scroll vertically and horizontally. **Fullscreen** hides the app header, tab strip and contents; **Esc** restores the previous layout. The contents pane scrolls independently and wraps long chapter titles; narrow panes use a compact chapter selector and a **View** menu for zoom, fitting and fullscreen. The footer shows **Page X of Y**, section number and scroll progress. Pages are screen-sized portions of the current section, recalculated for window size, zoom and text size; they are not printed-book page numbers. **Keys** lists shortcuts. Click the page or Tab into its visible focus outline, then use:

- **Up/Down:** scroll a little; **Page Up/Down** or **Shift+Space/Space:** scroll a page.
- **+ / −:** zoom; **0:** fit/reset zoom; **F:** fullscreen; **Esc:** exit fullscreen.
- **Home/End:** start/end of the current section; **Left/Right:** previous/next section.
- **C:** show/hide contents; **F6:** switch focus between reading and contents.
- In the contents list, **Up/Down**, **Page Up/Down** and **Home/End** move focus and reveal the row; **Enter** opens it.
- **Tab/Shift+Tab:** move between controls. Reading keys are suspended while menus or Settings are open.

Code and other plain-text files open in a bounded read-only viewer with line numbers, find-in-file search and **Copy all**. It accepts UTF-8 and BOM-marked UTF-16 text up to 16 MB and rejects binary content. Examples include `.py`, `.js`, `.tsx`, `.html`, `.css`, `.json`, `.toml`, `.rs` and many other text extensions. An unknown extension can still open if its contents decode as text. Opening source only displays it. LaTeX has a separate explicit compilation action described below.

LaTeX source (`.tex`, `.latex`, `.ltx`) stays read-only. In the macOS build with
the bundled compiler, **Compile PDF** runs a local background build and shows the
result beside the source on wide windows. **Cancel**, **Compiler output**,
**Show PDF** and **Save PDF** manage the build and result. Recompile after saving
source changes in an external editor; there is no automatic compilation on open.
See [LaTeX](LATEX.md) for offline package coverage and platform limits.

Images open read-only with Fit, zoom and pan; **Edit in Images** in the top bar imports the original into the editor without moving it. Camera RAW files with an embedded preview can be viewed; RAWs without one need the Images editor. The viewer limits a source file to 256 MB and a preview to 2400 pixels on its longest edge.

Audio and video files open in Reader's embedded local player with Play, Pause and seek controls. See [Media](MEDIA.md) for supported formats and current limits.

ZIP, RAR and 7z archives open in Reader tabs with a searchable file list. Use **Extract all** or select items and choose **Extract selected**; Polymath creates a new output folder. See [Archives](ARCHIVES.md) for the supported entries and safety rules.

PDF editing, conversion, signing and the full command catalog live in the separate [PDF Tools](PDF_TOOLS.md) workspace. PDF narration lives under **Settings → Voice**; see [Voice](VOICE.md). For coding agents, `app.preview {path}` is always read-only; `app.open {path,edit:true}` opens Markdown or plain text in Writer. See [the agent guide](USING_WITH_AGENTS.md).

Reader’s 44-point shared header groups compact presentation and editing actions. The Polymath icon and wordmark return Home; the workspace label follows a short divider. File tabs use a neutral selected surface, an accent underline and a separate close button; Open sits beside tabs when they fit. PDF and office-preview page navigation, zoom and fitting form a centered group in the bottom toolbar, leaving the narrow right sidebar for panels. The embedded viewer uses a thin scrollbar. Favorites, Compress and Split sit at the right end of the file row; hover an icon for its label. Present is the primary action for slide decks. The app wordmark hides in narrow desktop windows to keep actions available.

## HTML documents and presentations (Mac source candidate)

HTML opens as read-only source. Choose **Preview HTML** to render local content
inside Reader. HTML slide templates, Reveal sections and portable embedded
presentation packages have Previous/Next controls and a slide counter.
**Present** uses this window without a timer; **Escape** or **End Show** returns
to Reader. Ordinary HTML uses a scrollable page. Preview expands a split reading
area while retaining both tabs; **Source** returns to the original text.

Local styles, SVG, images, fonts and media are snapshotted without changing the
source. Embedded package slides and assets stay in memory. Imported executable
scripts, remote resources, forms and embedded frames are inactive. **Details**
lists skipped content or unsupported saved edits. Preview currently accepts
UTF-8 HTML up to 16 MiB and 500 slides; adjacent assets are limited to 512 files,
64 MiB each and 128 MiB total. Files outside the HTML folder are unavailable.

This is an unshipped 0.9.3 Mac candidate. See the
[validation record](testing/html-presentation-validation.md) for actual checks;
this section does not establish Android/Windows support or a tested new DMG.


On macOS, the red close button checks for unsaved work before quitting the desktop app. One small helper stays in the menu bar. Choose **Open Polymath** to launch the app again. **Command+Q** or **Quit Polymath** exits both the desktop app and helper. The shortcut helpers use Apple's [agent application setting](https://developer.apple.com/library/archive/documentation/General/Reference/InfoPlistKeyReference/Articles/LaunchServicesKeys.html#//apple_ref/doc/uid/20001402-108256)
in an [embedded helper Info.plist](https://developer.apple.com/documentation/xcode/build-settings-reference)
to avoid briefly registering as ordinary apps. Quit stops both helpers.
