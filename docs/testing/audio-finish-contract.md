# Audio reversal, silence removal and noise

This is an original Polymath contract for `reverse-audio`, `remove-silence`
and `noise-generator`. The [capability inventory](audio-finish-reference-options.json)
distinguishes published capabilities from unobserved controls. These choices do
not claim equivalence to another implementation, interface or output signal.
Implementation and verification status belong in the validation receipt.

## Source-based tools

Both tools process the whole selected audio stream from an audio or video file.
They preserve its sample rate (8–192 kHz) and channel order (1–8 channels).
Outputs are new WAV files: PCM16, PCM24 or Float32. Integer samples round and
clamp to the representable range; Float32 retains finite decoded values.
There is no implicit gain, resampling, channel mixing or transition fade.

Decoded interleaved Float32 samples spool into a private file, capped at 256 MiB.
Output is capped at 256 MiB; all processing has a 120-second deadline and
cancellation checks. In-memory buffers remain bounded. Malformed, empty,
nonfinite or incomplete sample frames fail without publishing a file. Temporary
work is removed on completion or failure. The source and any existing
destination remain unchanged; publication uses the existing no-clobber path.

**Reverse audio** reverses sample frames, retaining channel order inside each
frame. A preview is the first 30 seconds of the complete reversed output, so it
starts at the source's end. Reversing only the source's first 30 seconds would
violate this contract.

**Remove silence** uses the largest absolute sample across all channels in each
frame. A frame is quiet only when this value is strictly below
`10^(threshold_dbfs/20)`. Opposite-phase channels therefore cannot cancel each
other during detection. Controls:

| Control | Default | Bounds |
|---|---:|---|
| Silence threshold | −40 dBFS | −80 through −10, whole dB |
| Minimum quiet run | 250 ms | 10–10,000 ms |
| Padding beside sound | 50 ms | 0–1,000 ms |

Durations become sample-frame counts using ceiling. Eligible quiet runs meet or
exceed the minimum. Internal runs retain padding at both ends; a leading run
retains padding nearest the first sound, and a trailing run retains padding
nearest the last sound. Overlapping padding removes nothing. All-quiet input
returns an explicit no-audio-remains error, even when shorter than the minimum.
Output concatenates the exact retained samples. Abrupt edits can click; no hidden
crossfade changes them. Preview equals the first 30 seconds of the final output.
Reports describe original/output duration, removed duration and removed regions.

## Reproducible noise

All colors produce 48 kHz mono PCM16. Duration is 1–300 seconds, default 10;
volume is 1–100%, default 30. An exact unsigned 64-bit seed, default 1, accepts
zero and the maximum value. The same settings reproduce the recording. Playback
starts only after Play; Save WAV never plays audio.

SplitMix64 supplies uniform `[-1,1)` excitation. White uses it directly. Brown
uses a one-pole 10 Hz low-pass filter. Pink sums 12 independently excited one-pole
filters with cutoffs `10 * 2^i` Hz, `i=0..11`, and weights `1/sqrt(cutoff)`.
Each filter uses `a=exp(-2π*cutoff/48000)` and
`y[n]=a*y[n-1]+(1-a)*x[n]`. Analytical stationary variances set nominal RMS to
0.16 at 100% volume; volume then applies linear gain. Individual recordings vary.
Final PCM conversion clamps to its representable range.

A fixed one-second warm-up is discarded. Full-duration 5 ms endpoint ramps
match the other generators. Preview uses identical warm-up, seed and full-length
ramp timing, preserving the output prefix. The intended power-density slopes
over 125–4,000 Hz are approximately 0, −3 and −6 dB/octave for white, pink and
brown respectively; independent spectral tests verify the useful band rather
than asserting an ideal infinite-band spectrum. No therapeutic effect is claimed.

## Verification gates

Independent tests must check channel/frame order, exact retained intervals,
precision, thresholds, padding, silence errors, reproducibility, spectral slopes,
level behavior, preview identity, invalid input, cancellation, collision and
source preservation. Actual 300-second pink-noise generation has a separate
bounded benchmark. Native app and physical-input acceptance, packaged releases
and the final security audit remain separate from component verification.
