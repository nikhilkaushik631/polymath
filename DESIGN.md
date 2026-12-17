# Polymath design

A desktop workspace used in both daylight and evening light. Neutral surfaces support a restrained set of workspace colors in light and dark themes; document colors remain independent. Preserve 125% interface scale and narrow editor sidebars.

Use a compact shared top bar with Polymath identity, a Home return button, the active workspace name, and essential controls. Keep a compact divider beside the brand without reserving space for a Home sidebar. Home enters Reader, PDF Tools, Writer, Sheets, Slides, Images and Video without a redundant permanent tab row. Workspace switches keep existing work in memory; a dot beside the current workspace marks unsaved changes. Label the file action Open without an ellipsis. A gear opens one Settings window for appearance, voice and chosen-folder access; Light and Dark choices live under Appearance rather than in the top bar.

Home uses locally embedded Inter Regular, Medium and Semibold. Real font weights distinguish a 30-point page title, 19-point section titles, 13.5-point action labels and 11.5–13.5-point supporting text. Use these real medium and semibold weights in Home and Utilities chrome; each editor retains its document fonts and restores its own interface fonts when activated.

Home has no library rail. A single editorial opening panel gives the local Open a file action, its shortcut, and a drag-and-drop cue. When files exist, Continue working shows up to three actual recent files in one compact list, with their order, name, containing folder and format. All workspaces then use compact, neutral launcher tiles with one restrained color marker and a consistent icon; Music and Archives are equally easy to find. The tile grid adapts from five columns to one so the searchable file library appears much sooner than it did with large illustrated cards. Recent files and chosen folders appear as compact source selectors above a surfaced, full-width file list, with Add folder beside them. Keep branding once in the shared top bar. Settings → Appearance holds Reduce motion. Music opens an audio-filtered local file picker and routes playback into a Reader tab. Do not use a user's document, invented activity, or a prefilled template as decoration. The canvas scrolls vertically.

File format labels in Continue working and library rows are small tinted tags keyed to the file's workspace color. Their width follows the format name, with a compact height and no heavy outline; the filename remains the visual anchor.

Document surfaces have a short 180 ms hover/focus lift, a press response and a visible keyboard focus ring. Hit targets never move. No idle animation or entrance sequence. Reduce motion replaces the lift transition with an immediate state change, and the preference is saved. First launch reads the macOS Reduce Motion preference; an explicit Polymath setting takes precedence thereafter.

An empty library has a charcoal onboarding panel with Choose folder, local-storage guidance and a drag-and-drop hint. Hide search and filters until there are files, a selected folder or an active filter. Do not invent recent documents or activity. Populated libraries use full-width keyboard-accessible rows, filename search and type filters. Keyboard focus scrolls file rows and folder entries into view; Reduce motion also disables animated focus scrolling. Empty folders offer Refresh files, keeping the header as the only general Open action. Empty, loading, unavailable and no-match states explain the next action. Folder listings remain bounded and nonrecursive. Truncate long paths and folder names with full values available on hover.

Home's light canvas and document trays are grayscale 250/237. Dark values are 22/35. Primary ink is 25 or 240; secondary ink is 102 or 172. Reader and PDF Tools use deep blue, Writer teal, Sheets green, Slides terracotta, Images amber, and Video coral. Use each color for its workspace indicator, selected controls and primary actions, with softer variants in dark mode. Keep document canvases neutral and preserve contrast for text and focus. Use 7–9 point corners for controls and 12–14 point corners for larger cards and panels. Preserve crisp document pages and spreadsheet grid lines. File-type filters use fully rounded 32-point pills, with a selected state and outlined neutral inactive states. Split filters into two visible rows at narrow widths; keep search below them.

The main icon is an original monochrome folded-aperture mark, with a strong silhouette at Dock sizes. Workspace symbols use consistent geometric forms and a single stroke weight. Asset masters live in assets/icons; generated platform icons are reproducible through packaging/icons.sh. Inter and Lucide assets are reused from Reader with their original licenses. Legacy Manrope source and generation scripts remain in assets/fonts and packaging for provenance, but are no longer embedded by Home. All shipped assets are recorded in ATTRIBUTION.md.

Reader is the first destination for every supported file. Its persistent tab strip switches among PDF, office, source, CSV/TSV, image, audio, video and archive files and closes each independently. A deliberate Edit action opens the original in Writer, Sheets, Slides or Images. Reader shows PDFs with PDF-tool controls hidden, previews office files as locally generated in-memory PDFs, displays CSV/TSV in a scrollable table with resizable columns, and displays source text read-only with line numbers, find and copy. PDF and office-preview reading positions are saved locally per file and restored when reopened. A star in Reader pins the active file to Favorites on Reader's landing page; neither action changes the document. Markdown and plain text share Writer's editor and Save As format choice. PDF Tools is a separate workspace using the same PDF session; its complete catalog is visible by default, with category dividers and vertical scrolling. Reader's mode bar uses tabs that fit within its own height and swaps the wide command search for a search icon when space is tight. This pass follows the installed Impeccable product guidance, UI UX Pro Max interaction/contrast guidance, and shadcn icon conventions. The existing Rust/egui architecture takes precedence over generated web/mobile design suggestions.

Reader and PDF Tools each have a purposeful empty state with a clear local-file action and task-oriented secondary content. Code preview uses a distinct read-only surface, a compact search, line numbers and an explicit copy action. Settings groups Appearance, Voice and Files into bordered, readable surfaces with a slim navigation rail. Keep native document canvases and editing ribbons functional while the common shell sets hierarchy and navigation. Use local state feedback and visible hover/focus targets; do not invent dashboard metrics or decorative fake documents.

Reader media uses a dark video stage with fitted frames, an inline play overlay, a full-width seek track beneath the stage, Previous and Next, 30-second skips, live volume, and a centered transport row. Full-screen video hides the app chrome and keeps a compact transport at the bottom. Pinch zooms a video around the pointer, drag pans it, and Fit restores the whole frame. Audio centers a local abstract record graphic with actual title, artist and album tags when present, filename fallback, and the same seek and volume controls below. Music also supports full screen. A collapsed Up Next pane reveals the local folder queue with name, artist and album sort controls through a compact chevron. The Reader blue anchors the header; coral is reserved for the active play control and progress. The outer surface still follows light/dark appearance. Space toggles playback and arrow keys seek five seconds. These interaction patterns take cues from VLC and YouTube Music while retaining Polymath's own artwork and controls.

Images opened from Finder or Home enter a focused read-only viewer with centered fitted pixels, EXIF orientation, pointer-anchored trackpad pinch zoom and drag-to-pan. A single bottom action strip groups dimensions, one Fit to window command, numeric zoom and full screen. The top-bar Edit in Images action is the deliberate handoff into Lightcraft's editing library. Viewing never imports or alters the source file.

Shared actions, Reader source search, media transport and queue sorting, and Settings motion use the local egui 0.36 port of egui-shadcn controls, mapped to Polymath's semantic colors. Source and Markdown headings open in a narrow, resizable egui_dock outline. Keep its Document pane read-only and use egui_extras tables to virtualize long outlines and media queues. Do not put dock tabs across Home or around the existing editor ribbons.

Reader's landing content uses the available window width, including its recent-file list and drop target. Video keeps the filename in the Reader tab, begins the stage directly below the small context row, and gives the frame the remaining height at the source aspect ratio. Seek, transport, time and volume stay visible beneath it. Avoid a duplicate Now Playing title or codec footer that shrinks the frame.

EPUB prose fills the reading pane with small, fixed margins and generous line spacing. Zoom changes text size and reflows within that width; it does not narrow the page. Cover art remains fitted to the viewport. Mouse-wheel and two-finger trackpad scrolling work over prose and its margins. Its narrow contents sidebar wraps long titles and scrolls independently; narrow split panes use a contents menu. Keep navigation, zoom, Fit to page, fullscreen and text sizing in a wrapping toolbar; narrow panes group viewing controls in a View menu and shorten the pagination footer. Fullscreen reading hides the host header, file tabs, contents, toolbar, footer and EPUB scrollbar. A shared Fullscreen action and F11 enter this mode; Escape restores the previous controls and contents visibility. Keep mouse, trackpad and keyboard scrolling available while the controls are hidden. Show screen-based page numbers for the current section, section number and scroll progress below the page; recompute pagination as the viewport and typography change. Reading and contents have visible keyboard focus; F6 switches between them, while Tab can leave either region. The Keys menu explains navigation. Reader shortcuts must yield to controls, popups and Settings.

## Shared chrome contract

Presentation previews in Reader use one fitted, centered slide in fullscreen. Hide annotation tools and the continuous page stack; retain small margins and the document's aspect ratio. Keyboard and wheel navigation change slides, and Escape restores the reading layout and zoom. This is separate from the Slides editor's Present action.

Each editor owns its document canvas and task-specific tools. The host bar, navigation, sidebars, tab strips, dialogs, and controls follow one palette: light canvas 250, white raised surface, ink 25, muted ink 102, border 218; dark canvas 22, raised surface 35, ink 240, muted ink 172, border 62. Use the active workspace's existing accent for selection, focus, and primary actions. Keep desktop shell icon actions at 30 points with an 8-point radius and a visible keyboard focus ring. Toolbars group navigation on the leading side and context actions on the trailing side; move or compact actions before labels clip. Auxiliary sidebars start closed and expose compact directional chevrons with clear hover names. This includes Reader panels, media queue, source outline, Slides thumbnails and Notes, and Images edit tools. All desktop workspaces use the shared 44-point header. Reader, Writer, Sheets, Slides and Images use a shared file strip (38 points in editors, 40 in Reader) with shared icon/title/close grouping, a neutral active surface with a subtle border, rounded corners and regular-weight title, unsaved indicators, filename-extension-preserving truncation and keyboard focus. Overflow exposes previous/next scroll controls; keep Open file and the counted Open files menu outside the scroll region so every file remains discoverable. Reveal the active file after switching without forcing the strip back while scrolling. Keep presentation actions together, with Present primary and Edit secondary; anchor Favorites, Compress and Split at the trailing end of the file row. Omit the wordmark at narrow desktop widths, retaining the app icon and named actions. The Settings content column stays bounded so opening it never covers the whole document window. Preserve the 125% interface zoom and the narrow sidebar defaults.

Settings uses a stable, centered modal bounded to the viewport, a 180-point navigation rail and independently scrolling content. Below 640 points, replace the rail with a category dropdown. Use theme previews, a visible Done action, native keyboard focus and modal input isolation. Wheel and trackpad momentum must stay within Settings, including at its scroll boundaries; the covered document stays stationary. Keep common reading controls before the collapsed custom-voice form. App-owned notices, external-link prompts, and unsaved-work confirmation use one neutral modal surface, a clear title, readable detail, and actions aligned at the trailing edge; destructive actions have a distinct color and explicit consequence. Keep implementation details out of the Ask Polymath panel: show local processing status in plain language. Empty utility pages keep one clear primary file action instead of repeating it inside the empty state.

Reader images have one Fit to window action, zoom and pan, and a full-screen mode that hides the host bar; double-click enters full screen and Esc exits. Video opens with the queue closed so its stage uses the available Reader width and height. Full screen retains a compact transport. Playlist access stays visible. These patterns follow Apple's [toolbar](https://developer.apple.com/design/human-interface-guidelines/toolbars) and [sidebar](https://developer.apple.com/design/human-interface-guidelines/sidebars) guidance for grouped actions, adaptive width, and discoverable collapse.

Markdown opens as a formatted, read-only page with a source toggle beside Find. Search switches to line-numbered source so matches stay traceable. Preview content stays on a bounded paper surface, with clear heading sizes, code blocks, lists and tables.

Run `python3 tests/native_smoke.py` on the newly bundled application after UI changes. It captures light and dark screenshots for Home, Settings, PDF and office previews, source text, the four document editors, image viewing, and audio/video where FFmpeg is installed, plus image/video full screen. Inspect the resulting `target/native-qa/*.png` in addition to checking command results. The egui native window cannot be driven by browser Playwright; this authenticated local control and screenshot harness exercises the shipped renderer directly.

Read-aloud settings use a single aligned form column: visible labels above full-width voice and text fields, a bounded selector with full voice names on hover, and consistent compact playback actions. Group PDF narration and text-to-speech with a quiet divider; show PDF availability beside its action. Reading pace follows the same label alignment for Mac voices.

## Clipboard History

Clipboard History is a compact native floating panel. Its search and type filter share the header; pinned clips precede recents in the left list, with a readable preview and actions on the right. Keep the same Inter-sized text hierarchy, muted charcoal surfaces, cyan selection, rounded controls, and restrained separators as the rest of Polymath. Show the destination app for Paste and keep keyboard actions discoverable. Never show actual user clips in design examples or screenshots checked into the repository.

The macOS menu bar item uses a compact, monochrome Polymath mark adapted from the app icon.

## Video workspace

A selected clip opens from Reader through Edit video; the original remains untouched. The Video Home card leads to a separate timeline workspace. A dark frame preview sits above a bottom strip timeline with visible trim handles, clip selection, clear reorder actions, audio track controls, export quality presets, and a destination picker. Properties start closed, so the preview has room. Use coral only for selected timeline controls and progress. Exports use the installed local FFmpeg CLI on demand, show phase and progress, support cancellation, and publish a new MP4 without replacing source files.

### Focused Media tools

The Video workspace has a compact **Video timeline / Media tools** switch.
Utilities links directly to the Media library. Switching keeps timeline edits
and tool drafts separate, and stops hidden playback. The Media library uses
original Polymath cards grouped by Video, Audio and Inspect, with search and
clear task names. Tool forms have a scrolling body, contextual labeled controls
and a persistent new-copy action. An ordered file queue is prominent for joins;
single-source tools show the active file. Waveform range handles complement
keyboard-editable seconds or `mm:ss` fields. Keep audio controls, bounded frame
previews, export summaries and errors aligned within the same neutral surfaces.
Playback uses visible Play selection/Stop actions; Space yields to text editing.

Audio forms lead with the task's meaningful control: fades, channel routing,
precision/rate, speed, tempo or semitones. Explain whether pitch or duration
changes beside that control. Show predicted result duration and encoding before
saving, and distinguish Original from Result playback. Inspector and Waveform
show measured peak/RMS levels beside a labeled waveform; silence is explicit.
Waveform exports have a bounded preview, typed colors and compact color pickers.
Keep metadata behind readable disclosures and never make a technical option look
like a required step for unrelated tools. On narrow windows stack these sections
without shrinking input targets or covering the fixed action footer.

The source Media catalogue has 33 tasks; the eight Video, seven Audio lab and
three audio-finishing additions remain verification candidates. Video forms lead with size, crop, rotation, speed,
format or quality, then disclose shared settings under **More video settings**.
Keep the predicted output dimensions and duration close to these controls.
Use explicit **Update preview** and separate Original/Result frame panels;
source identity and settings determine whether a result is current. Preserve a
matching original while showing a clear stale-result prompt after edits.

Keep Media spacing local: 36-point desktop controls and 44-point narrow
controls, with the existing 125% desktop scale. Single-source identity,
metadata and file actions share a compact desktop row; joins retain their
ordered queue and explicit move controls. Place transform preview time and
Update preview above the frame comparison. Show Original and Result side by
side when the preview panel is at least 350 points wide; stack below that.
Keep the save/cancel footer compact and persistent. Busy states disable edits
without hiding cancellation; checkbox outlines remain visible at rest.

Reverse and silence-removal forms keep whole-stream scope visible beside WAV
precision. Label the silence threshold, minimum quiet run and retained padding
with their units; explain that quieter audio may be removed without suggesting
speech recognition. Show output duration and removed time after completion.
Noise uses three named color choices, duration and volume; move the exact seed
under Advanced while retaining visible validation and keyboard access. Play and
Save stay separate; never start sound on selection or configuration changes.

Audio generators use a **Generate** group with source-free forms: meaningful
frequency, waveform, timing or meter controls, a measured/estimated output summary,
explicit Play/Stop and a fixed Save WAV action. Do not show a file chooser or
invent a waveform for source-free work. Normalize keeps source identity and its
shared-channel peak control. Spectrogram previews carry actual measured metadata,
labeled axes and time-sampling limitations under the same source/settings key.
No audio starts merely by opening a tool or editing a value.

Frame tools share a named Current / Many / Sheet selector. Show frame count and
sheet columns only when relevant; explain ZIP output and the 12-frame contact
preview limit beside the preview. Full-resolution Current/Many exports must not
be confused with bounded display previews. Label saved image/ZIP metadata as
output properties, while inspector/waveform source properties remain explicit.
Retain scrolling bodies, fixed save actions, keyboard controls and readable
light/dark layouts at 125% scale. New source counts do not imply verified delivery.

## Compress workspace

Compress uses a single batch queue for PDF, Office, image, audio and video files. A compact quality selector and destination choice sit above the queue. Each row shows type, original size, progress or an error; completed rows show the new size and percentage saved. Neutral surfaces and restrained teal accent connect it to the rest of Polymath. Compression runs only on request, keeps originals, and publishes new copies only when smaller.

## Whiteboard workspace

Whiteboard opens to a focused local board library on launch, with New board and readable rows for Open and Rename; each row shows its item count, and the last active board is identified without invented activity. The editor has visible All boards, Rename and Save board actions, alongside the existing automatic save status.

Whiteboard uses a white paper canvas in both app themes, with a faint dot grid that recedes behind real work. Neutral app chrome and a restrained warm accent keep the drawing tools distinct from Images. The short header names the current board and shows save status. A compact toolbar groups Select, Hand, an ink picker, a visual shape picker, notes, color, width and history. The ink picker offers Pencil, Pen, Marker, Brush and Highlighter with visible stroke samples. The shape picker shows recognizable thumbnails and text names in a small grid; choosing a shape keeps the canvas visible and makes that tool active. The narrow left rail lists boards and keeps rename, clear and delete in a small board menu. The selected object inspector uses paired fields for position and size, followed by grouped rotation, flip, appearance and arrange controls. Selecting an object with either Select or Hand shows four corner resize handles and a round rotation handle on a short top stem; dragging empty canvas with Hand pans. Keep handles visible and consistent in screen size at every zoom, and leave them out of exports. Empty-state guidance sits directly on the canvas and disappears after the first object. Visible canvas controls provide zoom in, zoom out and reset alongside pinch zoom. Imported images remain embedded in the local board file. Export writes a separate PNG or SVG; ordinary edits save the board locally.

Toolbar section labels share the same 34-point height as their icon actions. Dragging empty canvas with Select draws a warm-accent selection box; fully enclosed objects form a group with a visible bounding frame and grouped move, duplicate, front and delete actions.

Read-aloud uses a compact native floating panel at the bottom right of the active screen, above the Dock. Keep the existing dark utility palette, SF typography and cyan accent. Its single 44-point Stop control stays available during both preparation and playback without taking keyboard focus. Loading has a restrained scanning waveform; cloned playback shows an RMS envelope decoded from the generated audio file, with elapsed and total time. The canvas draws only while active, honors system and app Reduce Motion, and disappears on Stop or completion. Surface errors in the same panel with a Close action. The panel stays available when the main window is closed or another app has focus.

## Android phone contract

Android uses the same egui engines behind a dedicated phone shell. Home starts
with one prominent Open a file action, followed by real recent documents and a
compact two-column workspace grid. Keep document names and continuation actions
more prominent than the launcher grid. Do not add invented activity or decorative
documents. Home, Files, Workspaces and Settings use labeled Lucide navigation;
Files, Workspaces and Settings fill the remaining content area with a fixed title
and Done action plus independently scrolling content. They preserve the open
editor and undo history.

Use the existing bundled Inter family for phone chrome, with the active engine's
installed script fonts as fallbacks. Register it separately so document fonts
remain unchanged; use proportional text when the phone family is unavailable.
Reuse the licensed Lucide assets. Neutral light/dark surfaces and restrained
workspace accents match the desktop palette. Small action labels use normal ink
on tinted selections; accent icons, selected shapes and explicit focus outlines
communicate state without reducing text contrast.

Keep primary touch targets at least 48 points inside compact 56-point navigation
and editor action rails. Pair icons with short visible labels rather than wide
desktop-style button rows. Horizontally scrolling file tabs retain access to open
documents. Scroll/Edit is an explicit canvas mode so swipes do not accidentally
move document objects. Tools uses a workspace-specific title, a visible Done
control, search and grouped command rows; its body scrolls independently while
retaining a glimpse of the document. Inspectors become bounded bottom sheets.
On short screens, search scrolls with the command list while Done stays visible.

Use Android display density at 100% egui zoom; desktop stays at 125%. Respect
system-bar and keyboard insets. System file access uses Android's document picker
and app-owned working copies. Back dismisses the current overlay before leaving
the editor. Preserve keyboard activation and visible focus on custom-painted
controls. Native screenshot checks must cover light/dark themes and narrow/short
viewports; desktop preview cannot establish TalkBack, IME, provider or lifecycle
correctness on Android. See [Android behavior](docs/ANDROID.md) for candidate
validation status and platform limitations.

#### Animation tools

Keep Animation as a distinct group in the original Media tools library. Use one
card per task and a focused settings surface beside a real output preview:
Extract GIF frames, Create an animated GIF, and Video to GIF. The source queue is
an ordered sequence with named move/remove controls; preserve deliberate duplicate
images. Keep frame-to-save separate from preview-frame navigation.

Playback starts only through Play, with Pause and a labeled scrubber. Clearly
identify a shortened or downscaled preview and its display-only timing clamp.
Place canvas, fit, background, timing and loop controls in their respective
sections; advanced palette quality remains secondary. Save PNG, Save ZIP and
Save GIF labels must match the selected output. Preserve narrow-screen scrolling,
44-point actions, visible focus and the shared restrained light/dark surfaces.
External catalogues inform capability research only; no reference layout,
branding, assets or component styling is used.


### Portrait reading and file actions

Phone headers use one workspace title and an icon-only, named overflow action.
Home navigation stays in the bottom bar. Reader owns one File actions menu by
the filename, with Edit, Slideshow when applicable, and Read aloud exposed in
the file toolbar. Keep long filenames truncated within the allocated row; Export
has a separate fixed touch target. Sheets use a fixed title/dismiss row and one
scrolling body. Disabled capabilities remain visible with a useful reason.

EPUB prose uses licensed Literata on portrait paper pages (1:√2) with stable
margins and line spacing. Zoom reflows text inside the paper and preserves the
source position. App controls retain the interface font. Select mode lets finger
drags select text; Scroll mode pans. Reading a PDF page or EPUB chapter never
requires selecting text first. Raphael preview belongs in Settings and file
reading actions. Validate 320, 360, 390 and 412 point portrait widths.


## Utilities workspace

Developer references use compact query/filter controls above full-width, structured entries. Keep the first matching entry and its primary Copy action visible at desktop scale. Place Entries/JSON alongside full-result Copy/Save in one wrapping toolbar; details use aligned labels, selectable values and compact trailing Copy controls. Narrow layouts stack fields and scroll in one outer region. Distinguish file-content evidence, confidence and filename hints; never present a prefix signature as whole-file validation.

### Original Polymath direction

Treat external tool catalogues as capability inventories only. The Utilities
interface is an original native workbench within Polymath: shared application
chrome, a narrow task rail, searchable launchers, preserved scratch work, and
focused input/result panes. Do not reproduce reference-site layouts, branding,
illustrations, icons, or wording. Reuse Polymath's licensed Inter/Lucide assets
and semantic neutral/teal tokens. Prefer useful density and measured wrapping
over landing-page heroes, decorative statistics, or repeated promotional cards.

Apply the six design skills through this native product contract: intentional
hierarchy and identity from frontend-design/design-taste-frontend; keyboard,
contrast and responsive guidance from ui-ux-pro-max; explicit reusable rules
from taste-design; critique and live review from impeccable; consistent controls
from the existing egui-shadcn port. Native conventions and this repository's
125% scale take precedence over web-specific CSS, font swaps or animation recipes.

### Image task workspace

Images keeps a compact **Photo editor / Image tools** switch. Entering Images
from Utilities opens the tools library; **Edit in Images** continues to open the
photo editor. Preserve both sessions when switching. Hide editor document tabs
while the tools pane is active, and route its Open command and drops into the
image queue rather than importing into the hidden editor.

Group the image library into Convert, Transform, Effects and Inspect, with individual
bordered tool cards and visible keyboard focus. A selected task has a compact
title/return row, bounded file queue, clearly labeled options and a prominent
fit preview. Use a checkerboard to show transparency. Keep Preview and Save a
copy in a fixed footer; the body scrolls independently. Wide windows place
controls beside the preview; narrow windows stack them without horizontal
overflow. Metadata should have readable field/value summaries with selectable
details, rather than an unexplained wall of JSON. Clearly distinguish original
and resulting dimensions and invalidate the result after options change.

Process queued files serially. Keep original files intact, expose per-file
errors, and make cancellation available without hiding successfully saved copies.
Explain the 8-bit sRGB/export metadata policy once near the controls; avoid
repeating a paragraph in every queue row. These desktop source candidates do not
advertise Android provider support or a newly delivered installer.

### Business document workbench

Business documents are an original native task workspace within Utilities.
Group the ten document types into Sales, Payments & corrections, Purchasing &
delivery, and Time & expenses. Use real labeled controls and editable item rows;
do not turn document creation into a generic JSON input/output form. Preserve a
separate draft per type, stable row identities, visible focus, and undo after a
row is removed. Document names remain searchable from the tool library.

Use a compact icon/title header, quiet navigation, outlined draft import and
persistent Save draft, Open in Writer and Export PDF actions. Document choices
use grouped, keyboard-accessible launchers with distinct task icons, real host
font weights, descriptions and actual unsaved status. Fields use neutral outlined
surfaces and visible focus. At sufficient width, place review beside the fields.
Narrow layouts use persistent Edit/Review controls so a long item list cannot bury
the review. Page preview renders the generated PDF on a neutral backdrop. Provide
Fit page, scrollable Fit width, page navigation and a separate selectable Details
view. Invalidate a preview after edits; generate it explicitly, never on every
keystroke. Cache only the current PDF/page. Printed pages use an original restrained A4 layout with Inter,
teal headings, repeating table headers and aligned financial totals. Prices never
appear in a generated packing-slip schema. No sample customer or financial data
should appear as decoration or automatically populated content.

### General tool library

The current scope is **67 enabled Utilities**. The native library is a working
index, not a promotional category page. Keep Polymath's neutral canvas, Inter
Regular/Medium/Semibold and existing muted teal accent. The original direction is
compact, readable and immediately actionable; no external catalogue's visual
system is copied. Treat landing-page typography, hero images and perpetual motion
suggestions as inapplicable to this native product workspace.

Use a 188-point desktop navigation rail with compact 30-point rows and 16-point
icons. Keep Overview, Favorites and Recently used above an independently scrolling
category list. Align category counts in quiet badges; mark the current category
with a tinted row and narrow accent stroke. Keep the Workspaces section below the
category scroll. Short windows replace its five routes with one keyboard-accessible
Workspaces menu so module destinations remain reachable. Focused rows scroll into
view, and Escape dismisses the menu. Put Search tools in the compact content header with
its Cmd/Ctrl+K shortcut. The overview starts with **Selected tools**: JSON
Formatter, HTTP Client, Folder Inspector, Hex Viewer and Add or subtract days, filtered through
the enabled registry. These are actual saved Keep choices, not fabricated favorites
or usage. Show Continue working only for real in-memory drafts/jobs. Below these,
group the remaining individual tools by task category without duplicate cards.

Each tool is a distinct, full-target action with a meaningful icon, real name,
short description and separate accessible favorite control. Keep category headings
compact and counts factual. Avoid a wall of category cards, giant document banners,
marketing metrics or repeated navigation links. Use three columns on wide content,
two on medium content and one on narrow windows, with measured text wrapping and
matched row heights. No descriptions or controls may overflow their card.

Use one consistent 8–12 point corner scale, neutral strokes and surfaces,
restrained hover/pressed feedback and a visible keyboard focus ring. Search,
category and favorites filters must remain usable with a no-match explanation and
clear reset action. No custom scrollbar or idle animation. On narrow windows,
collapse navigation into wrapping controls and preserve a single vertical page.

Favorites and recent entries come from recorded tool IDs. Search matches all
whitespace-separated tokens across names, IDs, descriptions and categories.
Changing category or returning from a tool must preserve its draft, options,
result, error and running job. File/media links route to existing workspaces;
they do not add duplicate utility implementations. Documents remains an existing
workspace route, with copy limited to the enabled generator rather than rejected
quote/shipping generators.

The selected tool has a compact icon/title header and a short description.
On wide, tall desktop windows, that header spans both panes so Input and Result
begin on the same baseline. Short and narrow windows keep the header in the
scrolling form. Leave 16 points between input fields and the result divider.
Use real semibold titles and medium action labels from the installed host fonts,
white/raised-neutral input surfaces, and simple spacing between option groups.
Avoid wrapping the entire options form in another bordered panel.
Keep additional explanation under About this tool. Use smaller desktop header
actions while retaining 48-point mobile targets. Completed results sit beside
inputs in a resizable right pane when at least 760 points of content width are
available; inputs and results scroll independently. Narrow windows keep the
stacked layout. Register keyboard focus in reading order: inputs, options,
result actions, then the fixed Run footer. Resizing must preserve drafts and
keep native preview content inside the result pane. Secondary actions use outlined 36-point
controls on desktop and 48-point controls on mobile. Editors share padded neutral
surfaces, with consistent label spacing and visible focus outlines. Keep one **Run tool** primary action in a separate fixed footer;
clip the scrolling body above it and preserve keyboard reading order. Use
single-line inputs for scalar values, URLs, versions and colors; keep code,
prose and lists multiline. Separate option groups with spacing and subtle dividers; pair fields
only when there is enough width, and align editors below wrapped labels.
Bound multiline options to 180 points and retain their complete values.
Calculator and business JSON results may show up to 12 labelled scalar summary
rows before the exact selectable output. Keep Copy and Save attached to the
result, with small Lucide icons on file and result actions; summaries never
replace or reformat exported values. Plain-text writing results use the reading
font, while structured and code output remains monospaced. Use a raised neutral
result pane with direct controls and a bordered editor, without an outer card
around the editor. Empty results remain a compact instruction. Stable result
control IDs survive transient copy notices.
Long content uses a bounded preview with explicit full-result Copy and Save
actions. Give scrolling results at least 160 points of height so long forms do
not compress them to a few lines; short content may shrink to fit. Keep
descriptions to one or two sentences; detailed formulas and bounds belong in the
guide or result. Parameter-only calculators omit the unused text editor.

HTML/CSS formatting uses an original source/result workbench. Keep language and
Beautify/Minify choices distinct, with separate drafts for each language. Wide
windows align source and result; narrow windows stack them with bounded editor
scrolling. Label the primary action explicitly (Format HTML, Minify CSS, etc.).
Keep Copy/Save beside selectable read-only output and disable them when stale.
Show UTF-8 byte counts and preservation notes without rendering or executing source.

For the eight Design generators, empty or edited results use a compact instruction
strip, leaving the input pane usable before Run. Once output exists, expose a
resizable result pane with a visible divider; retain its size separately for each
tool and compact/wide layout. Keep Preview/Code and Copy/Save with the result,
Run in the fixed footer, and the native preview canvas outside the scrolling form.
The canvas rectangle must remain clipped to the result pane after resizing.
Amount in Words leads with the complete wrapped phrase, followed by numeric
context; **Copy words** copies only that phrase without replacing full JSON export.

The earlier scoped form checks passed **69 Utilities tests** and **16 Design GPU
cases** (eight generators in desktop light/narrow dark at 125%). The
[primary](docs/testing/design-resize-visual-review-primary.json) and
[secondary visual reviews](docs/testing/design-resize-visual-review-secondary.json)
cover actual retained images. They verify form layout, not native HTML/CSS preview
rendering, mouse-driven divider behavior, export dialogs or release acceptance.
The [current layout receipt](docs/testing/utilities-layout-validation.json) records
the subsequent compact headers, desktop columns, keyboard checks and native
light/dark preview review, including the retained startup timeout.

On phones and windows below 720 points, omit the navigation rail and show one
scrollable page at a time: the library with wrapped category controls, or the
selected form with **All utilities** as its return action. Preserve visible
labels, keyboard focus, safe areas and IME insets; retain the 48-point touch-target
guideline. Browsing categories and switching workspaces must preserve the eight
in-memory tool sessions and running jobs. Keep **Reset tool** available even for
generators without an input field; confirm **Clear tool** before removing input,
options and result. Confirm replacement before opening the import picker over
unsaved work. Persist only favorites and recent IDs, never text, results,
credentials or secret options.

The earlier **202/548** acceptance baseline is historical and is superseded by
the saved scope selection. The dashboard has its own [native workflow and six-capture visual review](docs/testing/utilities-dashboard-receipt.json); it does not inherit platform acceptance from earlier catalogue layouts. See
[Utilities](docs/UTILITIES.md) for current evidence; installer, APK and physical-device
acceptance remain separate.

The 188-tool macOS mobile-preview build received visual review of top/result
views at 320×640 and 412×850 in both themes, plus the percentile form. These
representative checks support the shared layout; they do not certify every
form, Android rendering or physical touch behavior. See the
[native receipt](docs/testing/utilities-native-receipt.json).

The ten newest forms on the 198-tool candidate were also checked at 320×640 in
both themes. The resulting minimum-height fix keeps long results readable in
long forms. See the [latest-form receipt](docs/testing/utilities-198-native-receipt.json).

Code generators use a contextual content selector, labeled inputs and a separate Appearance and size group. Keep a stable preview beside desktop controls; stack and scroll the panes in narrow layouts. Provide explicit Generate, Save PNG and Save SVG actions. Collapse encoded content until requested, especially WiFi credentials. Preview fitting must preserve the export dimensions and quiet zone. Clear stale images on input changes while retaining hidden mode drafts.

### HTTP and cURL workspaces

Give HTTP Client and cURL Converter distinct cards in Developer, sharing one
transient request draft. HTTP leads with method, URL and **Send request**; the
converter leads with cURL import and generated source. Keep Send exclusive to
HTTP. Group body and header editing in labeled sections, with advanced transport
options under Limits. Use desktop columns and a single scrolling narrow layout;
keep Cancel reachable while a request runs. The converter offers eight named
source targets with separate Copy and Save actions.

Responses show status, timing and size above Body and Headers views. Render
received content as inert selectable text, marking binary data as Base64 and
bounded previews explicitly. Keep complete output separate from the preview;
editing a request marks its old response stale. Use visible borders on editable
fields and keep scrolling editor outlines inside their clips. Never persist
request credentials or use real endpoints as decorative examples.

## Desktop media controls

Keep Reader playback familiar: a full-width timeline and compact transport anchored below the stage, a collapsible folder playlist, and a prominent Play/Pause action. Fit portrait video within the stage without shrinking the transport. Keep short windows usable, with controls wrapping rather than scrolling away. Use existing native controls and Polymath colors; original record artwork represents audio without inventing album art. Explicit audio-file opens start playback. Session restoration and Video editor previews stay silent. Pause cancels pending autoplay, and keyboard shortcuts yield to focused controls and dialogs.

## Compact document and playback chrome

The desktop header is 44 points high with a 30-point control baseline and
12-point outer margins. The app icon and wordmark form the Home action; a short
vertical divider separates the workspace icon and label. Do not repeat a Home
icon, slash breadcrumb or selected workspace pill. Document actions use compact
icon/label buttons, followed by a short divider and the shared utility icons.
Use the Reader accent for Present and media Play; retain visible keyboard focus.
File tabs have a neutral selected surface and a subtle rounded border, without
stacked pill borders. Place Open immediately after the tabs when they fit; keep
overflow controls available when they do not. Reserve the trailing end of the
Reader file row for Favorites, Compress and Split, separated from the tabs.

Reader navigation forms one centered group in the horizontal footer: page field and total, previous
and next page, zoom, fit, and a page-display menu for less frequent view actions.
The document sidebar contains panel selectors only. Use thin canvas scrollbars.
The media timeline sits above three aligned groups: volume on the left, the
five playback actions centered on the whole pane, and Stop/speed/playlist/fullscreen
on the right. Narrow panes keep playback centered and stack the other groups
below. Timeline and volume sliders retain accessible names without redundant
visible labels. Avoid a second filename above the picture; the file tab owns it.

The PDF reading footer uses the narrow options bar, compact 30-point icon targets, an editable page number followed by `/ total`, and separate page and zoom groups. History and rotation stay in Reading options; the row centers when there is room and scrolls horizontally inside narrow split panes. Keep editable fields compact and preserve document-specific action targeting.
