# Audio inspection, conversion and timing contract

## Scope and identity

Eight original Polymath task forms extend the existing Media tools library:
`audio-fade`, `stereo-to-mono`, `audio-inspector`, `audio-waveform`,
`audio-converter`, `audio-speed`, `audio-tempo`, and `audio-pitch`.
These are implementation candidates until their recorded checks and release gates
pass. The 548-ID objective and accepted baseline remain unchanged.

Public reference controls establish capabilities only. Polymath keeps its native
Inter/Lucide typography, light/dark surfaces, compact source panel, grouped cards,
keyboard focus, responsive forms and fixed action footer. No reference interface,
source, imagery or branding is copied. The six-skill mapping remains in DESIGN.md.

## Signal semantics

All audio transforms operate on the selected source stream and optional interval.
The source-relative interval is selected before timing changes. Channel routing,
rate conversion, timing/pitch processing and gain precede fades. Fades refer to the
**result duration**, including a speed/tempo change, not the original duration.
A preview retains the complete processing graph and only limits the encoded result
to its first 30 seconds. Original playback bypasses effects and encoding settings.

- **Speed:** 0.25–4×; duration becomes source duration divided by factor and pitch
  follows the factor. The UI step is 0.05×.
- **Tempo:** 0.25–4× with pitch retained. A bounded chain of supported tempo stages
  changes duration by the inverse factor. Stretching can affect sound quality.
- **Pitch:** −12 to +12 semitones in half-step increments; off-step requests fail. Frequency ratio is
  `2^(semitones/12)` and duration is retained. Rate change plus compensating tempo
  uses the existing local runtime; no optional model/plugin download is assumed.
- **Fades:** linear in/out envelopes; nonnegative durations must fit the resulting
  selection. The focused form provides decimal seconds, a waveform interval,
  −24 to +12 dB gain and mono conversion. Gain applies once; boosted integer PCM
  can clip. Existing Media presets keep their defaults.
- **Channels:** mono mix averages source channels; mono-to-stereo duplicates one
  channel; stereo swap requires two input and two output channels; the left/right
  extraction presets save that channel as mono. The core also supports an explicit
  stereo layout for extracted channels. Invalid source routing fails
  before output publication.

## Encoding, analysis and exports

WAV supports PCM16, PCM24 and IEEE Float32. “32-bit” is explicitly float, not
integer PCM. Preserve source rate by default; the form also offers 16, 22.05, 32,
44.1, 48 and 96 kHz. Output size estimates use actual output duration, rate,
channel count and sample width. Existing M4A behavior remains available where
appropriate. Input documents and media are never overwritten.

Audio inspection shows source duration, container, codec, rate, channels, bitrate,
size, sample format/precision and bounded available metadata. Missing fields stay
unavailable. Peak dBFS is the maximum absolute sample across the complete selected
stream; RMS dBFS uses the all-channel mean-square signal. Silence is represented
as negative infinity in the UI and optional null values in serialized analysis.
These are audio levels, not perceptual loudness/LUFS.

The waveform is a bounded peak envelope, not a spectrogram or sample editor. Both
inspection and waveform workflows can save a PNG; the waveform tool has typed
foreground/background colors and bounded color pickers. PNG defaults are
1280×320, foreground `#111111`, background `#FFFFFF`; explicit dimensions are
bounded to 320–4096 by 128–1024. Source metadata and JSON reports remain separate
from waveform image exports. Images use original Polymath rendering.

## Resource and verification requirements

Reuse existing local-only runtime lookup, one-worker execution, cancellation,
diagnostic limits, private staging and atomic no-clobber publication. Preserve
32-source/8-GiB-file/16-GiB-combined input limits and 6-hour/2-GiB output limits.
Timing transforms validate **predicted output** against these limits before work.
Full-stream measurements must not retain full PCM in memory. No system settings,
network services, installed bundles or user files are changed by tests.

Independent tests must inspect WAV headers and decoded samples, frequency and
duration for speed/tempo/pitch, channel mapping, linear fades, silence, rates,
preview boundaries, exact invalid-setting rejection, peak/RMS, PNG colors and
bounds, collision protection and unchanged source hashes. Each named form also
needs registration/dispatch and rendered narrow/desktop checks. Component tests,
actual app bridge workflows, native mouse/keyboard/file pickers, physical sound
quality and packaged delivery have separate receipts; no one gate proves all.
