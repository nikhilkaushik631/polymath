# Voice in Polymath

Mac **1.1.2/build92** raises Raphael’s quiet speech by about 6 dB. A soft limiter keeps loud peaks below full scale. The Texture-tuned A voice plays at **0.79× when started in the app UI**. This is a pitch-preserving playback adjustment only: model files, saved comparisons and the global helper default are unchanged. Historical 0.85× measurements below describe earlier runs. [Microphone cloning validation](validation/macos-1.1.0.json).

The voice picker displays **Raphael** for the tuned Pocket Fast voice and hides two older Qwen comparison profiles and one LuxTTS comparison profile for Raphael. Other custom voices remain available. The stored reference recordings and model files are retained. [Archive and voice picker validation](validation/macos-1.1.1.json).

The installed Mac voice behavior described below belongs to 0.8.6. The 0.8.8 migration candidate selects a locally built, source-pinned lean Voicebox 0.7.0 runtime (not a published upstream release) and a rebuilt whisper.cpp at `79b11911d9d38c4be2fc7dc8b4efeff3324c090f`, reusing the existing model. Mac Raphael (Pocket Fast) retains its existing voice reference. See [migration packaging](MIGRATION_PACKAGING.md) for candidate limitations and validation status.

Android 0.8.8 adds a separate, in-process Rust implementation of **Raphael (Pocket Fast)** using the same existing model, tokenizer and private voice reference. It reads the current PDF page, EPUB chapter or text passage offline, without the Voicebox runtime, Qwen/Lux engines or dictation. The engine has compiled for Android ARM64; phone audio, speed and likeness still require the owner's device check. See [Android narration and testing](ANDROID.md#raphael-read-aloud-implementation-and-phone-check) for installation, controls and current package status.

Dictation and PDF read-aloud run on this Mac. No speech or agent-control server starts during a normal Polymath launch. Voicebox's global shortcut and focus-aware paste informed Polymath's small native companion; Polymath continues to use its bundled whisper.cpp model for speech input and installed macOS voices for narration. The global companion runs only when **Dictate anywhere** is enabled. Polymath starts its bundled local voice engine only when cloned-voice tools are opened or used.

## Dictate into an editor

The toolbar microphone appears in Writer, Sheets, Slides and PDF Tools: click to start, then click to stop. It inserts into the selected editor field. It stays off Home and the read-only Reader view. Its language selection and last-transcript view are shared with global dictation.

Click a text field in Writer, Sheets, Slides, a Reader form/comment, or another editable Polymath field. Click the microphone in the shared toolbar, speak, then click it again. Polymath transcribes the recording with its bundled multilingual Whisper model and sends the text to the selected field or editor. Settings → Voice retains the last transcript so you can copy it if a custom editor field does not accept paste. Use the gear to choose a language before recording. Automatic language detection is the default; selecting the language is more reliable for short recordings.

The picker includes Hindi, Assamese, Bengali, Gujarati, Marathi, Tamil, Telugu, Kannada, Malayalam, Nepali, Punjabi, Sanskrit, Sindhi, and Urdu, along with English and other common languages. These codes are supported by the bundled whisper.cpp language table. Polymath uses installed macOS script fonts to display Indian-language transcripts in its interface; the fonts stay on your Mac and are not copied into the bundle. Accuracy varies by language, accent, microphone and audio quality. A short local Hindi speech sample produced Devanagari text with the bundled model; it was not word-perfect. Dictation creates text in the current editor; saving as DOCX, CSV, PPTX or PDF uses that editor's normal commands and format limits.

On first use, allow Polymath microphone access through the normal macOS prompt. The recorder writes a private temporary 16 kHz WAV while it is active. On Stop, the bundled `PolymathWhisper` process reads that WAV and writes a temporary transcript; Polymath then deletes both files. The model is packaged with the app, so no model download is needed after installation. Mac microphone permission is required to verify live recording; the app never changes Privacy & Security settings itself.

## Dictate into another app

Open **Settings → Voice → Dictate anywhere** and enable the shortcut. Select a text field in any Mac app, hold **Command + Option on either side of the keyboard** by default, speak, then release either key. Change the hold keys in **Settings → Shortcuts**; the choice is saved and applies immediately. A small floating status indicator shows recording and local transcription. Polymath sends the result back to the app and field that were focused when recording started. The last transcript also appears in Polymath's Voice settings. Use **Command+H** to hide the desktop app while keeping it running. The red close button quits the desktop app after checking for unsaved edits. Choose **Open Polymath** in the menu bar to launch the desktop app again. **Quit Polymath** also stops the menu-bar helper. Turn dictation off to stop its companion process immediately.

macOS may ask for **Input Monitoring**, **Accessibility**, and **Microphone** access for Polymath and its bundled helpers. Voice settings shows the shortcut's current state. If it says **Setup needed**, use **Open Input Monitoring** or **Open Accessibility**, enable the Polymath dictation entry in System Settings, then return and click **Check access**. The button restarts the companion to recheck permission. If System Settings does not open, go to Privacy & Security manually. Accessibility is needed to return to the original app and paste. If that fails, Polymath leaves the transcript on the clipboard for manual paste. The companion temporarily stages the transcript on the clipboard for Command-V and restores the prior clipboard items after the paste event if nothing else changed it. No speech data leaves this Mac; the WAV and text files are removed after transcription. Hold both keys briefly; a quick Command-Option-key shortcut will not start dictation. A conflicting global shortcut may still intercept the keys.

## Clone your voice from the microphone on Mac

1. Open **Settings → Voice → Read aloud → Create a custom voice → Clone from audio**.
2. Confirm **I have permission to use this voice** and click **Record and clone my voice**. Allow microphone access if macOS asks.
3. Speak clearly for 10–30 seconds. When you finish, pause for about 2.5 seconds to end recording automatically. This requires sustained speech and at least five seconds of recording. You can also click **Stop recording**. Recording stops at 30 seconds. Polymath transcribes the recording on this Mac, then creates the voice profile. An empty name becomes **My voice**, or **My voice 2** if the first name is taken.

To review a take or enter its transcript yourself, choose **Record with microphone** or **Choose audio file…**. You can listen to a microphone take, record it again, and edit the words before choosing **Create cloned voice**.

## Read a PDF aloud

On Mac, start Raphael with the headphones on the open PDF or EPUB. **Pause** holds the playback position and reading highlight. **Resume** continues from that position. Drag the grip on the floating panel to move it. While reading, Raphael prepares the next passage in the background. Raphael uses speech-only spellings for short interjections, elongated dialogue and repeated single-letter syllables. The text and highlight positions stay as written. Natural phrase breaks reduce mid-sentence pauses. On Mac, the player trims excess silence from generated audio and applies a five-millisecond fade at an abrupt ending. If a Reader window stays open across a Mac update, starting read aloud again uses the updated helper and continues beyond the first sentence.

In side-by-side PDF view, **Read selection aloud** reads the text you selected in that pane. On .txt and .text files, the headphones start the open document. Long Markdown documents and plain-text selections stream in short passages. The macOS clipboard service reports when its 4 MiB limit is exceeded.

Open a PDF in Reader and turn to a page with readable text. Click the headphones beside **Fullscreen**, labeled **Read aloud from this page**. Reader speaks the current page in short passages and continues through later pages. During Raphael playback, an amber highlight follows the spoken phrase. Reader scrolls to the next phrase when it falls outside the viewport, including across page boundaries. The highlight is independent of your text selection. Click **Stop reading aloud** to stop playback and clear the highlight. In recognized Dune titles, Raphael uses speech-only pronunciation hints for Chani and Fremen. In an EPUB the headphones start at the first visible paragraph and read to the end of the open chapter.

In fullscreen PDF or EPUB reading, use the **headphones** in the upper right. They turn into **Stop** during playback. The amber marker follows the spoken passage. For a lasting PDF annotation, choose the separate **Highlight text** button and drag over text. Press **Escape** to leave fullscreen.

Choose the voice in **Settings → Voice**. On Mac, Raphael (Pocket Fast) keeps one local model process running for the reading session. Installed macOS voices use the saved **Pace** setting. PDF narration uses the current working document, including unsaved text edits.

To read only a passage, select its text in a PDF and click **Read selection aloud** in Reader. The same installed voice is used; **Stop** ends playback. Image-only scans need a text layer first. Run Reader's OCR tool, then use Read aloud. For a book with a mix of text and image-only pages, narration skips pages without text. Polymath keeps a private temporary text file only while preparing and speaking; Stop or completion removes it.

Markdown files in Reader have a visible **Read aloud** button for the whole formatted document. Right-click a paragraph and choose **Read paragraph aloud** for a smaller passage. Select exact text in Markdown or another app, then press **Control + Option + R** by default, or choose **Read Selection Aloud** from the Polymath menu bar item. Change the key in **Settings → Shortcuts**. Use **Command+H** to keep the desktop app available while you work in another app. **Stop Reading** in the same menu ends playback. Polymath first reads the focused control's Accessibility selection; for web editors that do not expose it, Polymath briefly copies the selection and restores the previous clipboard contents without adding it to Clipboard History. The voice chosen in Settings → Voice is used, including a saved cloned voice. The floating panel opens at the bottom right and can be moved with its grip. It shows preparation, playback and Stop across apps. Raphael draws its waveform from audio reaching the output mixer. Voicebox clones use their generated audio file. The panel displays a speech-activity indicator for system voices. Reduce Motion uses a static waveform with time updates. Local cloned voices can take time before audio starts; the preparation panel remains visible throughout. Repeating the same passage while it is already active does not queue another generation. This action needs macOS Accessibility access for the Polymath helper; apps that block selection access or copying cannot supply text.

## Cloned voices and text to speech

### Fast local reading voice

The installed Mac app 1.0.4/build84 uses the approved **Texture-tuned A** checkpoint under the
existing **Raphael (Pocket Fast)** Reading voice selection, at **0.85× pace**.
The selector requires its local model, tokenizer, configuration and private
reference embedding. The former “Samantha (Pocket Fast)”
selection migrates automatically. The built-in macOS Samantha voice is unchanged.
Reader PDF narration, Markdown,
selected text and the global read-aloud shortcut all use that same saved choice.
This optional voice uses the small native Pocket engine instead of Voicebox's
LuxTTS/Qwen path. It streams into AVAudioEngine at a pitch-preserving 0.85× pace
with at most two seconds of source PCM queued, rather than waiting for a complete
paragraph. Its current streaming panel shows speech activity, not a file-derived
waveform. The other saved voices remain available for comparison.

The signed helper starts a loopback engine only for an active reading request.
Stop, completion and app exit stop playback and reap that engine; closing only
the main window preserves the enabled global read-aloud service. The approved
checkpoint, tokenizer and `texture-a.yaml` live in
`~/Library/Application Support/Polymath/PocketTTS/`, alongside the existing
`samantha.safetensors` reference. The configuration uses local paths only.
Neither private reference material nor gated model weights are shipped in the DMG.

This is the existing decoder-300/step-0300 model used for Texture-tuned A in the
November 9 and December 15 comparisons, with no new training. Its model SHA-256
is `bf04781d1efeb88a7769345a221be489f9af893fcc291e23ef7b4a1e62314ffe`.
The signed packaged helper passed playback completion, Stop, owner exit and
cancellation during startup at 0.85×. Its first playback-state signal took 0.55 s
in this short run; subsequent cases took 0.17–0.19 s. These are not cold-start
benchmarks or subjective likeness measurements. The optimized Mac app and DMG
passed release acceptance. See [delivery evidence](validation/macos-1.0.4.json)
and [Fast voice development](FAST_VOICE.md) for historical measurements.

### Existing saved voices

Open **Settings → Voice → Read aloud**. Polymath starts its bundled engine automatically. Choose a clear 10–30 second audio sample, give the voice a name, select its language, and enter the words spoken in the sample. Confirm that you have permission to use the voice, then choose **Create voice**. The profile appears under Saved voices and in the narration voice selector. Select it to read the open PDF, a selected passage, or text pasted into **Text to speech**. The same text box also works with installed macOS voices.

Polymath bundles the Voicebox 0.5.0 server engine and starts it on a random loopback port when needed; the separate Voicebox application is unnecessary. Voice profiles, logs and model weights live in `~/Library/Application Support/Polymath/Voicebox`. New English profiles use LuxTTS (about 1.4 GB in a clean local test); other listed languages use Chatterbox Multilingual (roughly 3 GB). Saved Qwen 0.6B profiles also work for English narration; its local model occupies about 2.4 GB and takes longer to generate than LuxTTS on an 8 GB M1 Mac. A standard Qwen profile uses its uploaded reference passage, not a full training corpus. Polymath 0.8.1 also supports imported, fine-tuned Qwen 0.6B packs: their linear adapters are fused into a separate model and the profile uses an isolated, offline cache under `Voicebox/trained/<profile-id>/models`. The original downloaded base model remains unchanged. The importer verifies model-file SHA-256 checksums before registration. Trained profiles remain ordinary Qwen profiles for compatibility with the bundled engine; the local pack manifest selects their model. Choose the imported voice under Settings → Voice → Reading voice. Fine-tuning does not reduce the underlying model size or guarantee a more accurate voice. The model downloads from Hugging Face on first playback, then speech generation remains local. Creating the voice profile itself does not download weights. A small native supervisor keeps the runtime tied to its parent from process launch, so quitting during engine startup also stops its process group. It also watches the local listener close during shutdown and bounds slow teardown inside the parent’s shutdown grace period. The engine exits with Polymath. Voicebox accepts up to 50,000 characters per generation, so use a selected passage for longer PDFs. Generated playback audio is stored in a private temporary file and removed when playback ends or you press Stop. Cloning quality depends on a clean sample and the selected model.

## Build and verification

### Fast voice evaluation — 8 November 2026

The performance reference is the Mac's built-in Samantha voice. With the same 535-character passage, native AVSpeechSynthesizer delivered its first PCM buffer in 0.768 seconds on the first trial and 0.047 seconds on two subsequent trials. These are audio-availability measurements, not microphone measurements of audible output. The existing trained Qwen profile took 270.86 seconds from the global shortcut to its observed player process for this passage; a warm LuxTTS request took 12.09 seconds.

A separate [Pocket TTS](https://github.com/kyutai-labs/pocket-tts) 18M prototype uses the official native Rust executable, without Python or PyTorch at inference. Two fresh-process tests with cached model files reached readiness in 0.685 and 0.927 seconds. Six requests with its public Alba preset delivered their first 100 ms of PCM in 0.016–0.023 seconds and generated the whole passage in 1.03–1.18 seconds. Process RSS after generation was about 179 MiB; this excludes operating-system caches. These tests establish a promising runtime, not a Samantha clone or an installed Polymath feature. Public preset voices did not match the owner-provided references closely enough to replace the existing voices.

The cloning-capable [Pocket TTS weights](https://huggingface.co/kyutai/pocket-tts) require accepting the publisher's model terms and local Hugging Face authentication. Their initial download returned HTTP 401; the public preset-only weights worked. Access was subsequently completed, as recorded below. Never bypass that access requirement or ask for a token in chat. Compare the permitted Samantha embedding with trained Qwen on identical unseen passages, and evaluate fine-tuning on the existing scene-separated dataset if needed. The deployment target is approximately 0.7 seconds from request to first audible speech, using a small native runtime, cached voice state, bounded streaming buffers and app-owned shutdown. Cold startup and app shortcut/audio-device overhead still require end-to-end validation.

An isolated LuxTTS experiment adapted 1.66M decoder parameters in a 122.7M-parameter model for 660 steps on server 230's free capacity. Validation loss fell from 0.05669 to 0.05102, but the generated passage failed its pronunciation check (ASR word error 0.9205). It was rejected and never installed. The experiment's GPU allocation peaked at about 1.45 GiB; existing GPU allocations returned to their original levels. Reproducible failed merged checkpoints were removed while adapters, scripts, checksums and receipts were retained. Lower validation loss or higher speaker similarity alone is insufficient for promotion.

The local native prototype, scripts, timings and implementation plan are under `~/Desktop/Samantha Voice Clips/Fast Voice Prototype/`; rejected-experiment receipts and small adapters are under `LuxTTS Training/`. Original app profiles and model caches remain unchanged by these experiments.

A subsequent eight-request probe on an original fixed passage measured first PCM in 0.0159–0.0243 seconds, with the next request starting in 0.0190 seconds after cancelling a long generation. Its child terminated and was reaped in 0.0038 seconds. Fresh-process readiness took 1.4084 seconds, so sub-0.7-second cold startup is not established. See [Fast read-aloud development](FAST_VOICE.md) for the reproducible script, raw receipt, memory measurements, access dependency and remaining quality/integration gates. This remains a preset-only runtime test, not an installed fast Samantha voice.

Later on 8 November, publisher access and local CLI login were completed. The pinned 18M cloning weights (111.7 MB) were downloaded and verified against the publisher's SHA-256. Exporting a permitted Samantha reference now works. Eight requests with that cached custom voice delivered first PCM in 0.0155–0.0325 seconds; the same Dune comparison passage generated completely in 1.0394 seconds including process startup. This is reference conditioning, not fine-tuning. Quality evaluation and actual Polymath playback integration remain separate gates; no app voice was replaced.

The sibling `../speech-engine` checkout is [whisper.cpp](https://github.com/ggml-org/whisper.cpp) at `0c7be696371069e0baa2515ed7aa08d5a5473aa6`. Build its static CLI and download the multilingual `small-q5_1` model as shown in the root README. `packaging/bundle.sh` compiles `PolymathRecorder.swift` and `PolymathGlobalDictation.swift` with the macOS SDK, bundles the speech binary and model, copies their MIT licenses, and signs the app. The exact model checksum is in `ATTRIBUTION.md`.

The bundled CLI was checked on local synthetic English, Spanish, Hindi and Tamil audio; Hindi produced readable Devanagari with minor errors, and Tamil produced Tamil script. A synthetic Bengali sample produced Devanagari even with Bengali selected; a larger Whisper model did not correct that sample. Indian language choices indicate model language-code support, not guaranteed accuracy or script fidelity. Reader's in-memory text extraction has a targeted test. A native cross-app text target verifies the helper can paste into another application. Live microphone capture and individual third-party editors still require user-granted permissions and acceptance on this Mac.
