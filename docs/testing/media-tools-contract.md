# Media Tools Contract and Verification

This is the declared desktop source-candidate contract for seven tools. It is
not a signed-app, Android, or reference-output parity receipt. Acceptance
requires the generated test report and visual/native checks for the exact
source hashes. The public capability inventory is recorded separately in
[media-tools-reference-options.json](media-tools-reference-options.json).
Product labels and interface design are original Polymath work.

## Operations

| Inventory ID | Native behavior |
| --- | --- |
| `video-trim` | Export source interval `[start,end)` to H.264 MP4. Re-encode for precise boundaries and retain the first audio track as AAC when present. |
| `mute-video` | Copy the video track to a new MP4 with **no audio stream**. An incompatible video codec/container combination fails rather than silently replacing it. |
| `extract-audio` | Export the selected audio stream as WAV or M4A, optionally selecting a range, gain, channel layout and fades. |
| `audio-trimmer` | Export a selected audio interval with optional gain, channel conversion and fades. |
| `audio-joiner` | Concatenate queued clips in their visible order, optionally inserting silence or applying linear crossfades; export WAV or M4A. |
| `audio-volume` | Multiply samples by gain, optionally trim, convert channels and apply fades; export a new file. |
| `video-inspector` | Report source/container/stream metadata, show a bounded frame preview, and optionally save metadata JSON. |

Only explicit source paths are read. Probing and processing use installed local
FFmpeg/ffprobe workers; they do not modify the Video editor timeline. Open
source/result routes into Polymath Reader. Missing runtimes must produce an
actionable error, not an installation or a network fallback.

## Timing, Channels and Samples

Trim ranges are in seconds, finite, inside the source duration, and at least
0.25 seconds long. Audio trims use decoded sample boundaries; video outputs
are limited by frame timing. Audio stream selection uses the absolute ffprobe
stream index. Omitted selection chooses the first audio stream; an absent or
non-audio selection fails. Joins select the first audio stream of each input.

Audio preserves the first selected source's sample rate, accepted from
8–192 kHz. Joining converts later sources to that rate. WAV is signed 16-bit
PCM; M4A is AAC at 192 kbit/s. M4A is lossy and may have codec padding, so its
checks use duration and signal tolerances rather than byte equality.

Mono input duplicated to stereo keeps each channel's original amplitude.
Stereo-to-mono conversion is `(left+right)/2`. More-than-two-channel mono
conversion averages channels; standard FFmpeg layout downmix is used for
multichannel-to-stereo and is disclosed in warnings. Export channel layout is
explicitly mono or stereo.

Gain spans 0–4 (0–400%). Apply gain once, without automatic normalization.
Integer PCM overflow clips to its signed range. The Volume operation's gain
and shared gain must not conflict. This percentage-based control covers the
observed reference gain span but is not an exact copy of its decibel steps.

Fades are linear amplitude ramps at the final output start/end. Their sum
cannot exceed the output duration. A hard join is ordered concatenation, with
no unintended overlap, silence or mixing attenuation. Gap duration is 0–60
seconds. Crossfade duration is 0–30 seconds, strictly shorter than every joined
clip; gap and crossfade cannot both be nonzero. Crossfades use complementary
linear ramps. For `N` sources, output duration is `sum(durations)+(N-1)*gap`
or `sum(durations)-(N-1)*crossfade`. Fades apply to the complete joined result.

## Inspection and Preview

Metadata includes file bytes, duration, container, bitrate and all streams,
with codec, sample rate/channels, frame rate, stored/display dimensions and
rotation where available. A frame request must be within the video's duration.
Its PNG fits within 640 × 640 and is limited to 2 MiB.

Waveforms represent absolute decoded float-PCM peak amplitude, not RMS or an
automatically normalized drawing. Signed 16-bit samples use a 32768 divisor.
At most 512 finite bins cover the source. Silence is zero.
The backend accumulates bounded audio frames and has a 90-second deadline.
Range controls, waveform dragging, time text entry, Space playback, output-size
estimates and narrow layouts require component and native interaction checks;
the numerical smoke test alone cannot establish those behaviors.

Selection previews render at most the first 30 seconds after applying the full
selection's fade graph. They do not move an ending fade to the preview boundary.
On Mac, inline playback uses the local output device through `afplay`; it has a
visible Stop action. Cancellation and normal object destruction request worker
shutdown; destruction waits up to two seconds for a cleanup acknowledgement.
Temporary audio belongs to that worker and is removed after rendering/playback
exits. Process/PCM checks do not prove physical audibility or speaker quality.

## Resource and Publication Rules

Accept at most 32 join inputs, 8 GiB per source and 16 GiB combined. A final
duration cannot exceed six hours; output cannot exceed 2 GiB. Probe timeout is
30 seconds; render timeout is 30 minutes. Per-process captured stdout is
bounded to 2 MiB and stderr to 64 KiB. Process arguments are passed separately,
input protocols/formats are restricted, and ordinary operation stays local.

Stage beside the chosen destination in a private directory. Check cancellation
before publication, then publish without replacing an existing destination.
Source/destination aliases and collisions must fail. Cancellation terminates
the worker and removes unpublished staging. A copy already successfully
published before cancellation is not retroactively removed. Original source
bytes must remain unchanged on success, error and cancellation.

## Independent Checks

`tests/media_tools_smoke.py` generates synthetic PCM directly with Python's
standard-library WAV writer: distinct tones, stereo channels, constant sample
values and mixed 32/44.1/48 kHz rates. Installed FFmpeg creates a tiny two-color,
two-audio-track video. No user file or reference-generated output is used.

The standalone Rust exchange calls the actual public core. Python separately
reopens results with ffprobe and decoded PCM/RGB and checks:

- Actual trim duration and red-to-blue frame order, with retained first audio.
- True absence of audio streams after mute, and rejection of extracting them.
- Selected-stream extraction, PCM range alignment, channel counts and codecs.
- Join order and reversal, preserved amplitude, gap silence and crossfade ramps.
- Gain, deliberate clipping, channel averaging, fades and sample-rate retention.
- Waveform absolute peaks, half-gain scaling, silence and the 512-bin bound.
- Metadata/thumbnail content, malformed media, invalid ranges/streams/options,
  collision/source-alias protection, pre-cancel and in-flight probe cancellation.
- Original SHA-256 values, bounded evidence size and retired staging.

The optional authenticated host lane starts with an empty owned Video timeline,
adds a synthetic clip, and verifies its clip state survives Media library/tool
selection, add, probe, export, Reader result opening and return to Video. This
proves schema integration, not mouse, keyboard, system-picker or release behavior.

## Bounded Commands

Only one compiler may run at a time. The component runner uses cached rlibs,
records source/dependency hashes, stops below a 3 GiB free-space reserve, caps
evidence, and removes its successful test executable. It does not run Cargo,
install an app or alter the dependency cache.

```sh
python3 tests/media_tools_smoke.py --fixtures-only --output artifacts/media-fixtures-new
python3 tests/media_tools_component.py --capture
python3 tests/media_tools_smoke.py --endpoint /absolute/owned-control.json --output artifacts/media-native-new
```

Each output directory must be new. Core/component acceptance, native input and
picker acceptance, and signed-package acceptance remain separate gates.
