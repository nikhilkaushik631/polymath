# Fast read-aloud development

December 17 installed Mac 1.0.4 update: the existing Raphael selection now loads the approved
Texture-tuned A decoder checkpoint through a local `texture-a.yaml`, at 0.85×
playback. Model, tokenizer and reference remain in Application Support and are
not bundled. The following November results describe the earlier model; they
do not establish latency for this update. The signed packaged helper passed
playback and cancellation checks at 0.85×; see [current validation](validation/macos-1.0.4.json). See
[Voice](VOICE.md#fast-local-reading-voice) for the current source configuration.

The optional Pocket profile is named **Raphael (Pocket Fast)** in 0.8.4.
Saved selections of its previous name migrate automatically. This rename does
not change audio, model weights or the built-in macOS Samantha voice. Historical
benchmark filenames and labels below retain their original names.

Last checked: 8 November 2026. This is an experimental plan and evidence record.
The optional native playback path is installed in 0.8.3; see
[Validation](VALIDATION.md) for the version actually installed and release results.

## Target and current decision

Use the existing permitted Samantha recordings to produce a voice approaching the
trained Qwen profile's identity, with approximately 0.7 seconds or less from a
read-aloud request to audible speech on the owner's M1 Mac. The baseline is the
Mac's built-in Samantha, not the LuxTTS clone. See [Voice](VOICE.md) for earlier
same-passage comparisons and the rejected LuxTTS adaptation.

Pocket TTS 18M is the current runtime candidate. Its official Rust executable
streams PCM during generation and needs no Python/PyTorch inference process.
Custom voice generation and runtime speed now work; listening quality is
**unverified**. Public preset voices were insufficiently similar
to the reference voice. Do not label them Samantha or replace the saved voices.

The owner completed publisher access and local authentication on 8 November.
The pinned 18M cloning checkpoint is downloaded and checksum-verified locally.
For another machine/account, the publisher's access terms at
[Kyutai's model page](https://huggingface.co/kyutai/pocket-tts) still apply;
credentials must never appear in chat, receipts, or logs. This is publisher model
access, not another macOS microphone/privacy permission.

The `hf` CLI is now installed locally through `uv tool install huggingface_hub`
(verified version 2.4.0). If a shell cannot find it, use
`~/.local/bin/hf auth login`. This version supports browser/device authorization;
complete it with the account granted model access, then check `hf auth whoami`.
Website access and local CLI authentication are separate steps. Do not store
temporary device codes or authentication tokens in these docs.

## Reproducible runtime probe

Run the opt-in script from the project directory, with a new output directory:

```sh
python3 tests/pocket_voice_probe.py \
  --binary "$HOME/Desktop/Samantha Voice Clips/Fast Voice Prototype/pocket-tts" \
  --output "$HOME/Desktop/Samantha Voice Clips/Fast Voice Prototype/runtime-probe-next"
```

The probe uses an original fixed passage, an isolated loopback server, and the
public Alba preset. It does not play audio or modify Polymath profiles. It validates
mono PCM headers and non-silent output, limits response size/time, records process
RSS, interrupts a long request, tests the next request, and terminates/reaps only
its own child. `--voice /absolute/path/voice.safetensors` allows the same checks
with a permitted exported voice once cloning access is available. Model downloads
and voice embedding preparation must finish before latency trials; a first run
without cached weights can exceed the readiness timeout.

The older Desktop benchmark copies contain temporary paths. Use this checked-in
script for new tests. The [raw receipt](benchmarks/pocket-tts-18m-2026-11-08.json)
includes the executable checksum, exact text, output hashes and measurements.

| Measurement | Latest observed result |
| --- | --- |
| Fresh process, cached weights, ready | 1.4084 s |
| First 100 ms of PCM, eight requests | 0.0159–0.0243 s |
| Complete generation, eight requests | 0.9211–0.9625 s |
| Generated audio duration | 23.56–24.28 s |
| First PCM on request following cancellation | 0.0190 s |
| RSS at readiness | 130.08 MiB |
| RSS after first/eighth request | 150.95 / 152.05 MiB |
| RSS after cancellation and recovery | 152.95 MiB |
| Child termination and reap | 0.0038 s; no forced kill |

These are PCM availability measurements, **not first audible speech**, and use a
different passage from the earlier Dune comparisons. Do not compare full-passage
times across different texts. RSS excludes OS caches; eight requests are a smoke
test, not proof of leak-free long-term use. Cancellation recovery indicates the
next generation was not blocked; it is not a direct measurement of decoder stop
time. Earlier cached startup trials were 0.685–0.927 seconds. The latest 1.4084-second
trial makes a guaranteed sub-0.7-second cold start unsupported.

## Downloaded custom-voice checkpoint

The local Hugging Face cache contains
`kyutai/pocket-tts`, revision `db04f0e653473e5c7333c69686ac92b7460b0c1d`,
file `languages/english_18m_2026-10/model.safetensors` (111,728,528 bytes).
Its SHA-256 matches the publisher's LFS metadata:
`0232b521bda3a94068855bc0d8d8b5c93f9058fbdfb2778678f08dda1009ce76`.
The existing tokenizer cache is reused. The precise local path and verification
receipt are in `Fast Voice Prototype/cloning-weights-receipt.json` on the Desktop.

Native `export-voice` successfully encoded the permitted reference from the
existing trained profile into `Fast Voice Prototype/samantha-18m.safetensors`.
This is reusable reference conditioning, **not a newly fine-tuned model**.
The custom-voice [eight-request receipt](benchmarks/pocket-tts-samantha-18m-2026-11-08.json)
measured first PCM in 0.0155–0.0325 seconds, complete generation in 0.8730–0.9538
seconds, final RSS 156.41 MiB and clean child termination in 0.0039 seconds.
The request after cancellation started in 0.0195 seconds. Readiness in this run
was 0.0550 seconds immediately after voice export with warm OS caches; this does
not supersede the earlier slower cold-start measurements.

A separate generation of the same 535-character Dune comparison passage completed
in 1.0394 seconds including process startup, producing 24.64 seconds of audio.
Both the original and a pitch-preserving 0.85× version with playback loudness
normalization are in `Fast Voice Comparisons/`. These files have not replaced the
app's selected voice. Audible onset through Polymath and owner listening approval
remain outstanding.

Initial screening of that Dune output gave ASR word error 0.1023 (88 expected,
82 recognized words) and mean speaker-embedding similarity 0.3325 against the
six existing references. Previous scores on the same passage were 0.4739 for
LuxTTS and 0.7326 for trained Qwen. These are automated screening measurements,
not perceptual scores; different conditioning references also affect the
comparison. The result supports further voice-quality work, not promotion of this
first Pocket sample. Receipt: `Fast Voice Prototype/samantha-quality-check.json`.

## Next checkpoints

1. **Custom voice — initial export complete:** compare the cached reference
   embedding with other clean permitted samples and the trained Qwen voice on
   identical unseen texts. Keep training, validation and test scenes separate.
2. **Quality:** evaluate pronunciation with transcription and human listening;
   use speaker similarity only as supporting evidence. Include short sentences,
   paragraphs, names, numbers and punctuation. Compare at the requested 0.85× pace
   with pitch preserved. If reference conditioning is insufficient, evaluate the
   publisher-supported small-model fine-tuning recipe before committing a run.
3. **Training, if needed:** use only free capacity on server 230, download on
   Puri first, preserve at least 24 GiB free disk, and bound this job's GPU memory.
   Do not touch server 225, stop other services, or clear other workloads' memory.
   Retain adapters and receipts; never promote a checkpoint on loss alone.
4. **Native integration — candidate implemented:** stream into a bounded playback
   buffer instead of waiting for the whole passage. Reuse cached voice state;
   do not start a server on ordinary app launch. The current candidate releases
   the engine after each request; persistent prewarming remains an option if
   further latency tests justify its memory cost.
   Stop must discard queued audio and cancel generation. Quit/disable must stop
   the owned runtime and release its memory. Closing the window must preserve
   explicitly enabled global read-aloud, clipboard and dictation services.
5. **Final voice-quality and latency gate:** measure request-to-audible onset through the actual app,
   separating warm use, cold start and download/setup. Report median, p95 and
   maximum over at least 20 warm requests; do not claim a 0.7-second maximum unless
   all measured requests meet it. Test repeated cancellation, long reading,
   memory over time, voice switching and shutdown. Obtain the owner's A/B voice
   judgment before declaring this the final replacement for trained Qwen.
   The owner requested immediate Reader access to the faster alternative, so
   0.8.3 exposes it as a separate optional choice while preserving the existing
   voices. It must still pass the normal signed-release and cleanup checks.

The standalone probes did not change the installed application. The subsequent
0.8.3 candidate adds native streaming with the same saved selection shared by
Reader and global read-aloud. `packaging/PolymathPocketSpeech.swift` owns its model
child and uses AVAudioEngine/AVAudioUnitTimePitch for bounded 0.85× playback.
It does not wait for a complete WAV. Stop signals the owner so it can stop audio,
terminate and reap the model, then remove staged text/status files.

`tests/pocket_speech_smoke.py` tests real native output start, completion, Stop,
owner exit and cancellation during startup. A repeated helper-only check measured
playback state at 0.5562, 0.2041 and 0.1517 seconds; a preceding cold test took
1.6169 seconds. Stop/owner-exit cleanup took 0.0468/0.0480 seconds in the repeated
check. All model children were reaped. These observations still exclude global
selection/shortcut overhead and are not microphone measurements of audible onset.
The existing Qwen/Lux voices remain available: this is an optional faster choice,
not a claim that the current reference clone matches Qwen's voice quality.
