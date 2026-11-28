# Compress files

Home → **Compress** opens a batch queue. Add several local files, drop files onto the workspace, or use **Compress** while a supported file is open in Reader. Choose **High quality**, **Balanced**, or **Small file**. The default destination is beside each original; **Save copies** selects one folder for the whole batch. Press **Compress queued files** to start, or **Cancel compression** to stop after the current worker observes cancellation.

Polymath never edits the source. It writes a temporary file in the destination folder and publishes a new `-compressed` copy only if the result is smaller. Existing outputs are never replaced; a numbered suffix is chosen instead. A completed row shows the resulting size and reduction, and opens its containing folder. Failed or non-shrinking files remain in the queue with an explanation. Clear the list to start fresh.

| Input | Output | Local method |
| --- | --- | --- |
| PDF | PDF | Existing PdfCraft PDF optimizer with preset image resolution and quality. Signed and protected PDFs may refuse optimization. PDF Tools retains the detailed optimizer controls. |
| DOCX, XLSX, PPTX, PPSX, POTX | Same Office extension | Repack ZIP entries at higher Deflate compression; optimize embedded PNG/JPEG images when FFmpeg yields smaller image bytes. Document, sheet and slide XML are copied. Signed packages are refused. |
| JPEG, PNG, WebP, BMP, TIFF | JPEG, PNG, or WebP | FFmpeg resizes to a preset maximum edge and re-encodes. PNG stays PNG to preserve transparency. BMP/TIFF become JPEG; check transparency before choosing those sources. Animated image formats are not handled. |
| MP3, M4A, AAC, WAV, AIFF, CAF, FLAC, Ogg, Opus | M4A | FFmpeg AAC at a preset bitrate. |
| MP4, M4V, MOV, WebM, MKV | MP4 | FFmpeg H.264 video and AAC audio with a preset size/quality level. |

FFmpeg must be installed locally for audio, video, and image compression. There are no uploads, network calls or background encodes. Lossy presets can reduce detail or change audio quality; retain the original and review each output before sharing it. A file already efficiently compressed may not produce a smaller result.
