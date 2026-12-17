# Slides

Slides is the presentation workspace. Open a `.pptx`, `.potx`, `.ppsx` or native Deckcraft file from Home to edit it. Reader can preview a presentation locally as an in-memory PDF; **Edit in Slides** opens the original. **Present** in the Reader toolbar or F5 starts a full-screen slide show from the beginning. Shift+F5 starts at the previewed slide. Press Escape to end the show. Polymath preserves the presentation session while you move to another workspace and checks its unsaved state on quit.

**Present** defaults to the slide-only fullscreen view, without a timer or notes. Presenter View is an explicit option for multiple displays; it includes notes, the next slide and elapsed time. With one connected display, Polymath shows only the audience slide even when that option is enabled. Escape or **End Show** returns to editing. On macOS, presentation windows stay separate from native window tabs. These changes are in the 0.8.7 candidate; see [validation status](VALIDATION.md) before replacing 0.8.6.

Use the slide rail, canvas and editing ribbon to compose the deck. Save an editable presentation or export PDF when you need a shareable fixed-layout copy. Check exported slides visually and reopen the editable file before handing it off, especially when fonts, images or page geometry matter.

PPTX paragraphs can carry font size, weight, family and color on `a:pPr/a:defRPr` while individual text runs leave those fields empty. Slides now inherits these properties during rendering and keeps them when saving the presentation. This fixes tiny or missing text in decks authored this way. Fidelity can still vary for unsupported PowerPoint effects, so inspect exported slides before sharing a complex deck.

In the December source candidate, the Video picker also includes `.avi`, `.ogv` and `.bik`. Playback follows the [Media format limits](MEDIA.md#december-source-candidate-additional-formats): AVI is limited to Motion JPEG and identified raw layouts, and Bink accepts only audio-free revisions f/i. Unsupported Bink is rejected before insertion changes the presentation. Native slideshow playback and release acceptance of these additions remain pending.

Coding agents should inspect `polymath_commands {workspace:"slides"}` for the supported slide, shape, text and export parameters and render the result for review. See the [Slides control protocol](../../slides/docs/control-protocol.md) for the full command schema.
