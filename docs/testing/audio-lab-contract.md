# Audio lab numerical contract

Status: implementation contract, not a test pass or packaged acceptance receipt.
The seven tool capabilities come from `audio-generators-reference-options.json`.
All numerical choices below are original Polymath behavior; the reference's
signal algorithms and output bytes were not established or copied.

## Source-free generators

`GenerateRequest { kind, output, options, preview_seconds }` uses typed
`GeneratorKind::{Tone,Binaural,Dtmf,Sweep,Metronome}` and
`GeneratorWaveform::{Sine,Square,Sawtooth,Triangle}`. Output is 48,000 Hz PCM16
WAV, mono except binaural stereo. Volume is 1–100%, default 30%. Duration is a
finite 1–300 seconds, default 10; full frame count is nearest integer of duration
× 48,000. PCM is nearest integer of `clamp(sample,-1,1) × 32767`.
Only kind-applicable controls are validated, plus shared volume.

Tone/base/sweep frequencies accept finite fractional 1–22,000 Hz; default tone
is 440 Hz, with C4 at 261.63 Hz. Binaural offset is 1–40 Hz in half-Hz increments,
default 10; left is the base and right is base plus offset. Both remain below
Nyquist. Tone, binaural and sweep use a 5 ms linear endpoint envelope
`min(1,n/240,(N-1-n)/240)` for full frame count N.

- Sine: `sin(2πfn/Fs)`.
- Square: odd sine harmonics with coefficients `4/(πk)`.
- Sawtooth: all sine harmonics with coefficients `-2/(πk)`.
- Triangle: odd cosine harmonics with coefficients `-8/(π²k²)`.
- Nonsine harmonics stop at `H=min(64,ceil(24000/f)-1)`, strictly below Nyquist.
  Each has Fejér weight `1-k/(H+1)`. This bounded, non-overshooting original
  synthesis has less high-frequency amplitude than a naive discontinuous wave;
  do not claim identical timbre or level to another application's oscillator.
Nonsine tones use a bounded 65,536-point periodic wavetable with linear
interpolation of that Fourier series. Table preparation is cancellable; rendering
then takes constant work per output sample.

- Sweep: linear instantaneous frequency, ascending, descending or equal;
  phase `2π(f0*t+(f1-f0)*t²/(2D))`, with D equal to full frame count / Fs.

DTMF accepts 1–1024 ASCII characters, case-insensitive A–D. Standard rows are
697/770/852/941 Hz and columns 1209/1336/1477/1633 Hz, arranged `123A`, `456B`,
`789C`, `*0#D`. Each recognized symbol has a 120 ms tone, then 60 ms silence,
including the final symbol; other ASCII characters consume 180 ms silence.
Unicode is rejected. Each sine contributes half the selected volume, with a
5 ms ramp inside the tone. All-pause sequences are valid silent WAVs. DTMF's
length comes from its sequence, not the shared duration field.

Metronome BPM is integer 30–260, default 120, and meter is integer 2–7 beats per
bar, default four. Beat k begins at `round(k*60*48000/BPM)`. A bar's first beat
uses 1500 Hz at full selected volume; other beats use 1000 Hz at 0.6 volume.
Clicks last 30 ms with envelope `min(t/.001,1)*exp(-t/.006)`; final clicks are
truncated at output end. No timer-driven synthesis or therapeutic claim.

Explicit preview accepts a positive finite cap ≤30 seconds and writes the prefix
of the full signal. Full-duration sweep phase and endpoint envelope are retained;
preview does not accelerate the sweep or add a new fade at its cap. Generating,
editing or opening a tool never starts playback automatically.

## Peak normalization

`NormalizeRequest { source, output, stream_index, target_dbfs, wav_encoding }`.
Targets are −12 through 0 dBFS in 0.5 dB increments, default −1. WAV supports
PCM16/PCM24/Float32; sample rate and all selected-stream channels are preserved.
One sample-peak gain `10^(target/20)/max(abs(samples))` applies to every channel,
preserving their relative levels. Silence stays silent. Finite Float32 input
headroom is accepted; nonfinite samples are rejected. This measures sample peak,
not inter-sample true peak, loudness or per-channel independent normalization.
Preview uses the full source peak, then emits only the first 30 seconds.

## Spectrogram

`SpectrogramRequest { source, output, stream_index, options }` selects logarithmic
(default) or linear frequency axis, Fast/Balanced/Fine quality, and floor −140
through −30 dBFS (default −90). The original Rust symmetric Hann FFT uses
N=1024/2048/4096 respectively and `N-1` in its window denominator. Bin amplitude
is `2*|FFT|/sum(window)` except DC/Nyquist use factor one. Channel **power** is
averaged before taking the square root, so antiphase stereo does not cancel.

At most 1424 windows include both source ends. Short inputs use one zero-padded
window; otherwise count is `min(1424,1+ceil((frames-N)/(N/2)))`, evenly spaced
from zero to `frames-N`. Long sources therefore have explicit temporal gaps;
this is a bounded overview, not an exhaustive transient detector. Strongest
frequency is the aggregate-power maximum excluding DC, reported without bin
interpolation; silence omits the value. Analysis supports 1–8 channels and
8–192 kHz, with six-hour/input and process limits.

PNG is 1536×768, with labels/axes and plot `[80,1504)×[24,704)`. Time increases
rightward and frequency upward. Linear spans zero through Nyquist; log spans
20 Hz through Nyquist. Multiple frequency bins sharing a pixel preserve maximum
power. Pixel intensity is `clamp((dB-floor)/(-floor),0,1)` interpolated through
these original RGB stops:

| Intensity | RGB |
|---|---|
| 0 | 12,18,32 |
| .25 | 23,65,108 |
| .5 | 21,139,148 |
| .75 | 124,204,134 |
| 1 | 255,231,128 |

Output metadata tags include `source_sample_rate`, `source_channels`,
`source_duration_seconds`, `fft_size`, `analysis_windows`, `frequency_axis`,
`noise_floor_db`, and `strongest_frequency_hz` when nonsilent. Those describe the
source/analysis; the saved result remains an image. No reference palette or
reference FFT equivalence is claimed.

## Publication and independent acceptance

Requests write a new destination through private staging and atomic no-clobber
publication; source files remain unchanged. Cancellation must retire staging and
must not publish a partial result. Invalid settings are rejected before output
publication. Tests use synthetic local inputs only, decode actual WAV/PNG outputs,
and assert source/sentinel hashes. `audio-lab-independent-fixtures.md` and the
Python oracle specify tolerances and resource bounds. Physical listening, native
UI, Android and packaged delivery are separate acceptance gates.
