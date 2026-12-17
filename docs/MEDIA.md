# Local media in Reader

Reader opens common audio and video files inside Polymath's own window. Use Home → Music for an audio-filtered picker, or Home → Open file, Finder Open With, or a file drop. The Music card opens the selected song in a Reader tab. It reads and probes the file locally on a worker thread. Explicit audio and video opens start playback once the local probe finishes. Reopening an already loaded media file resumes it. Restoring saved tabs and opening Video editor previews stay silent. **Pause** also cancels playback queued during loading. Space toggles playback and the left/right arrows seek five seconds. Click the video stage to play or pause. Switching away from Reader pauses playback. Images open in Reader's viewer first; **Edit in Images** opens the non-destructive editor.

Opening a song or video builds a non-recursive queue from other files of the same media type in that folder. The queue reads music tags in the background, displays real title, artist and album when present, and lets you sort songs by those fields or name. Unknown tags fall back to the filename. Use Previous or Next to move through the queue; when a file ends, the next one starts automatically. Audio and video both offer 0.5×, 0.75×, 1×, 1.25×, 1.5× and 2× playback presets; speed changes audio pitch. The full-screen action sits beside the bottom playback controls, and Escape leaves full screen. No folder is watched continuously and nothing is uploaded.

The desktop player keeps a full-width timeline and transport pinned below the media, including portrait video and short windows. Previous/next, 30-second jumps and Play/Pause stay centered on the viewing pane. Volume sits on the left and compact Stop, speed, Playlist and fullscreen controls on the right; hover icons for their names. Compact windows use two or three rows with bottom padding. The timeline shows elapsed time and duration with a circular scrubber. Play uses the Reader accent and a contrasting icon in both themes. Play/Pause, previous/next file, 30-second jumps, Stop, mute, volume, speed, Playlist and fullscreen remain reachable. The playlist docks beside the stage, or above the transport in narrow windows. Stop resets playback to the beginning; mute restores the previous volume. With the stage focused, S stops, M toggles mute and F enters fullscreen. Sliders and menus retain their own keyboard input. The video view uses a dark viewing stage. In full screen, video fills the window and the controls appear over its bottom edge when the pointer moves or hovers there; they hide after two seconds without activity. Click the video to play or pause, and press Escape to leave full screen. The audio view has original record-inspired art and shows real music tags where available. Transport, queue and sorting controls use the local egui-shadcn port, and egui_extras virtualizes long folder queues. It does not invent album art, artist names or track details.

Baseline audio extensions: `.mp3`, `.m4a`, `.aac`, `.wav`, `.aiff`, `.aif`, `.caf`, `.flac`, `.ogg`, `.opus`. Video extensions: `.mp4`, `.m4v`, `.mov`, `.webm`, `.mkv`. Supported tracks depend on the actual container and codec; the existing [DeckCraft media engine](https://github.com/storytold/deckcraft/tree/main/crates/media) handles MP3, AAC, ALAC, PCM, FLAC, Ogg Vorbis and Opus audio, plus H.264, HEVC, VP9 and AV1 video. Unsupported tracks report an error. The 0.9.8 Mac implementation opens audio/video through retained file handles with no encoded file-size ceiling; it no longer copies the entire file into memory or hides files above 512 MiB from the queue. Decoding uses bounded buffers and keeps structural decoder safeguards. The queue still lists at most 5,000 files from one folder. It has no subtitles, saved playlists or hardware video decoding.

## December source candidate: additional formats

The December candidate adds `.ogv`, `.avi` and `.bik` to the existing video extensions. Its in-app video list is `.mp4`, `.m4v`, `.mov`, `.webm`, `.mkv`, `.ogv`, `.avi`, `.bik`. A `.ogg` file is classified by its actual tracks: ordinary Ogg audio stays in the audio queue; Theora video enters the video queue. An extension identifies a container, not a promise that every codec in it can play.

| Container | Additional candidate playback scope |
| --- | --- |
| MP4/MOV and Matroska | H.264 8–10-bit 4:2:0 and 4:2:2, including independent luma/chroma depths. The display is RGBA8; HDR output and Dolby Vision enhancement processing are not claimed. |
| MOV/MP4; Matroska | Motion JPEG in supported JPEG sample entries; Matroska Motion JPEG. MOV also supports identified packed raw layouts. Unknown raw layouts and interlaced MJPA/MJPB field pairs are refused. |
| Ogg (`.ogv` or video-bearing `.ogg`) | Theora video with supported Vorbis/Opus audio. Chained or multiple Theora video streams are not supported. |
| AVI | Motion JPEG and identified uncompressed layouts, with supported audio tracks. Other AVI video codecs are not advertised; unsupported video or audio reports an error. |
| Bink (`.bik`) | **Audio-free Bink 1 revisions f/i only.** Files with any audio track, other revisions/Bink 2, alpha, grayscale or interlaced/unknown display scaling are refused explicitly. Sound is never silently discarded. |

Rotation, pixel aspect and crop metadata reach the video display; paused seeks refresh the frame without resuming playback. FFmpeg thumbnails account for sample aspect. Large files remain streamed through retained handles, with separate limits on individual packets, decoded frames and indexes rather than a 512 MiB whole-file limit.

These changes have focused engine regression coverage. Native candidate playback, packaging and release acceptance remain pending; they are not claims about the installed app or existing DMG. See the [candidate acceptance record](upstream-december/READER_SLIDES_ACCEPTANCE.md).

## Open-source choices

| Project | Fit for Polymath |
| --- | --- |
| [DeckCraft media](https://github.com/storytold/deckcraft/tree/main/crates/media) | Already a dependency, with Rust decoders, audio clock and video frame feed. Reused for the first in-window player without adding a runtime. |
| [egui-video](https://github.com/n00kii/egui-video) | Designed for egui, but its README requires FFmpeg 6 or 7 and SDL2. This Mac currently has FFmpeg 8, and bundling FFmpeg/SDL2 would increase the app and packaging work. |
| [lumina-video](https://github.com/lumina-video/lumina-video) | Promising hardware video decode and zero-copy rendering. Its current README targets egui 0.31; Polymath uses egui 0.36, so it needs an adapter or upstream compatibility work before integration. |

The current player prioritizes a small, local integration. File-backed playback remains software decoded: codec support, malformed-file safeguards and available machine resources still apply. Subtitles and hardware decoding remain separate work. The historical 0.9.8/build76 receipt covers the signed development build then installed at `/Applications/Polymath.app`; that receipt recorded DMG 0.9.7/build75 and an unchanged APK. It does not establish installation or release of the December candidate. See the [local-app receipt](validation/macos-0.9.8.json) for autoplay, fractional seek, large-file, renderer and lifecycle checks. The [large-media validation receipt](testing/media-large-files-validation.json) records 62 component/integration/queue tests, compressed-codec comparisons and opening/playback/pause/seek checks against the exact packaged executable. Sparse 513 MiB audio and 5 GiB video fixtures verify size handling without storing multi-gigabyte test data; they are not a long-video throughput or listening benchmark.

For coding agents, `app.open {path}` routes media to Reader. `app.media.inspect`, `app.media.queue {offset,limit}`, `app.media.play`, `app.media.pause`, `app.media.seek {seconds}`, `app.media.previous`, `app.media.next`, `app.media.sort {by:"name"|"artist"|"album"}`, and `app.media.fullscreen {enabled}` are available through the authenticated local control bridge. `document.inspect` in Reader also reports the current media file and playback state.

Video editing is a separate workspace. Open a video in Reader, then choose **Edit video**, or enter Video from Home and add clips. The timeline trims and arranges sources and writes a new MP4 through the locally installed FFmpeg CLI only on export. See [Video editor](VIDEO_EDITOR.md).

## Playback implementation

The native player retains file handles, streams audio, and decodes video on a
worker with a six-frame queue. Video keeps its original presentation timestamps.
Clock jumps (seeks and loops) restart decoding; a late decoded frame does not.
Development bundles optimize `craft-video` and `deckcraft-media` so codec work and
YUV conversion can keep pace with playback. Opaque decoded RGBA frames use a
checked bulk copy into the display texture, avoiding per-pixel alpha conversion.
H.264 decoding uses two workers and retains its pool across seeks. Hidden Reader
media remains paused.

The local `iris-desktop` implementation was inspected for comparison: its main
player uses continuous FFmpeg decoding, bounded queues, source timestamps and
cancellation for hidden views (`playback_decode.go`, `ws.go`, and
`frontend/src/NetworkPlayer.tsx`). Polymath retains its embedded Rust playback
engine and does not add Iris's webview/WebSocket transport.

### VLC research (16 December 2026)

VLC's [clock architecture](https://github.com/videolan/vlc/blob/master/doc/clock.md)
preserves source timestamps and describes an audio master clock for local files.
Its [decoder](https://github.com/videolan/vlc/blob/master/modules/codec/avcodec/video.c)
separates frame scheduling, bounded decoder threading, late-frame handling and
direct rendering. Polymath applies those principles with its existing audio clock,
a bounded video queue, no seek-on-lag loop, limited H.264 workers, retained decoder
buffers, and a bulk-copy path for already opaque RGBA frames. These changes are
original Rust code; VLC source or binaries are not embedded.

VLC also has a [VideoToolbox backend](https://github.com/videolan/vlc/blob/master/modules/codec/videotoolbox/decoder.c).
This update still uses software decoding; it does not claim hardware acceleration.
[LibVLC](https://github.com/videolan/vlc/blob/master/doc/standalone/libvlc.md) is an
embeddable library with its own library/plugin licensing and packaging requirements.
It was evaluated as a possible future backend, not added as a new runtime dependency.
