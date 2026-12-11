use super::super::{command, input, probe, stream_duration};
use super::*;
use std::{
    io::BufRead,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
pub(super) struct Plan {
    pub summary: AnimationSummary,
    info: MediaInfo,
    start: f64,
    delays: Vec<u16>,
}
fn delays(duration: f64, fps: u32) -> Result<Vec<u16>, String> {
    let n = (duration * fps as f64 - 1e-9).ceil() as usize;
    if n == 0 || n > 1800 {
        return Err("Video GIF requires 1–1800 output frames.".into());
    }
    let mut values = Vec::with_capacity(n);
    let mut previous = 0_u64;
    for i in 1..=n {
        let next = ((i as f64 / fps as f64).min(duration) * 100.0).round() as u64;
        let delta=next.checked_sub(previous).and_then(|v|u16::try_from(v).ok()).filter(|v|*v>0).ok_or("The selected interval produces a zero GIF delay; adjust its end time or frame rate.")?;
        values.push(delta);
        previous = next;
    }
    Ok(values)
}
pub(super) fn summary(path: &Path, o: &VideoGifOptions, g: &Guard<'_>) -> Result<Plan, String> {
    // Avoid opening FIFO/device paths before the existing media probe.
    if !fs::metadata(path).map_err(|e| e.to_string())?.is_file() {
        return Err("Choose a regular video file.".into());
    }
    let info = probe(path, g.cancel)?;
    g.check()?;
    let (sw, sh) = super::super::video::display_size(&info)?;
    let stream = info
        .streams
        .iter()
        .find(|v| v.kind == "video")
        .ok_or("Choose a source containing video.")?;
    let source_duration = stream_duration(&info, stream.index);
    let end = o.end.unwrap_or((o.start + 5.0).min(source_duration));
    let duration = end - o.start;
    if !source_duration.is_finite()
        || !duration.is_finite()
        || o.start < 0.0
        || end > source_duration + 1e-6
        || duration <= 0.0
        || duration > 60.0
    {
        return Err(
            "Choose a positive video interval inside the source, at most 60 seconds long.".into(),
        );
    }
    let width = if o.width == 0 {
        let scale = (640.0 / sw as f64)
            .min(4096.0 / sw.max(sh) as f64)
            .min((4_000_000.0 / (sw as f64 * sh as f64)).sqrt())
            .min(1.0);
        (sw as f64 * scale).floor().max(1.0) as u32
    } else {
        o.width
    };
    let height = (width as f64 * sh as f64 / sw as f64).round().max(1.0) as u32;
    canvas(width, height)?;
    let delays = delays(duration, o.fps)?;
    work_budget(width, height, delays.len())?;
    let summary = AnimationSummary {
        width,
        height,
        frame_count: delays.len(),
        duration_cs: delays.iter().map(|v| u64::from(*v)).sum(),
        loop_forever: o.loop_forever,
        source_count: 1,
    };
    Ok(Plan {
        summary,
        info,
        start: o.start,
        delays,
    })
}
fn timing_line(line: &str) -> Result<Option<f64>, String> {
    if !line.contains("showinfo") || !line.contains(" n:") {
        return Ok(None);
    }
    let value = line
        .split("pts:")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .ok_or("Video frame timestamp is missing.")?
        .parse::<i64>()
        .map_err(|_| "Video frame timestamp is invalid.")?;
    // settb=AVTB makes the integer PTS an exact microsecond clock. The
    // diagnostic's pts_time text has fewer significant digits on long clips.
    Ok(Some(value as f64 / 1_000_000.0))
}
/// Read raw fixed-size frames and their bounded showinfo timestamp stream.
/// The decoder is killed intentionally once the requested prefix is complete.
/// Child monitoring continues even while a pipe read or quantizer is occupied.
fn stream_frames(
    cmd: &mut Command,
    frame_bytes: usize,
    max_frames: usize,
    g: &Guard<'_>,
    mut consume: impl FnMut(f64, Vec<u8>) -> Result<bool, String> + Send,
) -> Result<(), String> {
    g.check()?;
    let timeout = g.remaining()?;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Cannot start local video decoder: {e}"))?;
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Decoder stdout is unavailable.".into());
    };
    let Some(stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Decoder diagnostics are unavailable.".into());
    };
    let failed = AtomicBool::new(false);
    let completed = AtomicBool::new(false);
    thread::scope(|scope| {
        let (times_tx, times_rx) = mpsc::channel();
        let fail = &failed;
        let errors = thread::Builder::new()
            .name("gif-video-timing".into())
            .spawn_scoped(scope, move || {
                let result = (|| -> Result<String, String> {
                    let mut reader = std::io::BufReader::new(stderr);
                    let mut total = 0_usize;
                    let mut frames = 0;
                    let mut diagnostic = String::new();
                    loop {
                        let mut line = Vec::new();
                        let read = (&mut reader)
                            .take(65537)
                            .read_until(b'\n', &mut line)
                            .map_err(|e| format!("Cannot read video timing: {e}"))?;
                        if read == 0 {
                            break;
                        }
                        total = total
                            .checked_add(read)
                            .ok_or("Video diagnostic size overflowed.")?;
                        if line.len() > 65536 || total > 2 * 1024 * 1024 {
                            return Err(
                                "Video timing diagnostics exceeded their bounded budget.".into()
                            );
                        }
                        let text = String::from_utf8_lossy(&line);
                        if let Some(time) = timing_line(&text)? {
                            frames += 1;
                            if frames > max_frames {
                                return Err(
                                    "Video decoder emitted too many selected frames.".into()
                                );
                            }
                            if times_tx.send(time).is_err() {
                                break;
                            }
                        } else if !text.contains("showinfo") {
                            let tail: String = text.chars().take(600).collect();
                            diagnostic = tail;
                        }
                    }
                    Ok(diagnostic)
                })();
                if result.is_err() {
                    fail.store(true, Ordering::Relaxed)
                }
                result
            });
        let errors = match errors {
            Ok(t) => t,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Cannot monitor video timestamps: {e}"));
            }
        };
        let fail = &failed;
        let done = &completed;
        let frames = thread::Builder::new()
            .name("gif-video-frames".into())
            .spawn_scoped(scope, move || {
                let result = (|| -> Result<(), String> {
                    for _ in 0..max_frames {
                        g.check()?;
                        let mut pixels = vec![0; frame_bytes];
                        let mut at = 0;
                        while at < frame_bytes {
                            let n = stdout
                                .read(&mut pixels[at..])
                                .map_err(|e| format!("Cannot read decoded frame: {e}"))?;
                            if n == 0 {
                                return Err(if at == 0 {
                                    "Video ended before the requested sample grid was complete."
                                } else {
                                    "Video ended inside a decoded frame."
                                }
                                .into());
                            }
                            at += n;
                            g.check()?;
                        }
                        let timestamp = loop {
                            g.check()?;
                            match times_rx.recv_timeout(Duration::from_millis(50)) {
                                Ok(t) => break t,
                                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                                Err(_) => {
                                    return Err("Video frame has no matching timestamp.".into());
                                }
                            }
                        };
                        if consume(timestamp, pixels)? {
                            done.store(true, Ordering::Relaxed);
                            return Ok(());
                        }
                    }
                    Err("Video decoder exceeded the selected-frame budget.".into())
                })();
                if result.is_err() {
                    fail.store(true, Ordering::Relaxed)
                }
                result
            });
        let frames = match frames {
            Ok(t) => t,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = errors.join();
                return Err(format!("Cannot read video frames: {e}"));
            }
        };
        let started = Instant::now();
        let status = loop {
            let problem = if g.cancel.load(Ordering::Relaxed) {
                Some("Animation processing cancelled.")
            } else if started.elapsed() >= timeout {
                Some("Animation video decoding timed out.")
            } else if failed.load(Ordering::Relaxed) {
                Some("Video frame or timing reader rejected the output.")
            } else {
                None
            };
            if let Some(message) = problem {
                let _ = child.kill();
                let _ = child.wait();
                break Err(message.to_owned());
            }
            if completed.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                break Ok(());
            }
            match child.try_wait() {
                Ok(Some(s)) => {
                    if !s.success() {
                        break Err("Local video decoder failed.".into());
                    }
                    break Ok(());
                }
                Ok(None) => thread::sleep(Duration::from_millis(20)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(format!("Cannot monitor video decoder: {e}"));
                }
            }
        };
        let read_result = frames
            .join()
            .map_err(|_| "Video frame worker failed.".to_owned())?;
        let diagnostic = errors
            .join()
            .map_err(|_| "Video timing worker failed.".to_owned())??;
        read_result?;
        status.map_err(|e| format!("{e} {diagnostic}"))?;
        g.check()?;
        if !completed.load(Ordering::Relaxed) {
            return Err("Video decoding did not complete the requested grid.".into());
        }
        Ok(())
    })
}
pub(super) fn encode(
    path: &Path,
    o: &VideoGifOptions,
    s: &AnimationSummary,
    count: usize,
    output: &Path,
    g: &Guard<'_>,
) -> Result<(), String> {
    let p = summary(path, o, g)?;
    if (
        p.summary.width,
        p.summary.height,
        p.summary.frame_count,
        p.summary.duration_cs,
    ) != (s.width, s.height, s.frame_count, s.duration_cs)
        || count == 0
        || count > s.frame_count
    {
        return Err("Video changed since its animation summary was prepared.".into());
    }
    let last = super::super::video::last_frame_time(&p.info, g.cancel)?;
    g.check()?;
    let origin = p
        .info
        .streams
        .iter()
        .find(|v| v.kind == "video")
        .and_then(|v| v.start_time)
        .unwrap_or(0.0);
    let seek = p.start.min(last);
    let last_target = p.start + (count - 1) as f64 / o.fps as f64;
    let mut cmd = command("ffmpeg")?;
    cmd.args([
        "-loglevel",
        "info",
        "-nostats",
        "-copyts",
        "-seek_timestamp",
        "1",
        // Keep keyframe preroll with its original PTS. Accurate-seek's own
        // discard step can apply an incompatible origin to offset streams;
        // the relative trim below already selects the precise source time.
        "-noaccurate_seek",
        "-ss",
    ])
    .arg(format!("{:.9}", origin + seek));
    input(&mut cmd, &p.info.path);
    let select = format!(
        "isnan(prev_selected_t)+gt(floor((t-{:.9}+0.0000001)*{}),floor((prev_t-{:.9}+0.0000001)*{}))+gte(t,{:.9})+gte(t,{:.9})",
        p.start,
        o.fps,
        p.start,
        o.fps,
        last_target - 0.000001,
        last - 0.000001
    );
    let filter = format!(
        "setpts=PTS-({origin:.9})/TB,trim=start={seek:.9},select='{select}',scale={}:{}:flags=lanczos,setsar=1,settb=AVTB,format=rgba,showinfo",
        s.width, s.height
    );
    cmd.args([
        "-map",
        "0:v:0",
        "-an",
        "-sn",
        "-dn",
        "-map_metadata",
        "-1",
        "-vf",
    ])
    .arg(filter)
    .args(["-fps_mode", "passthrough", "-threads", "1", "-frames:v"])
    .arg((count + 2).to_string())
    .args([
        "-c:v", "rawvideo", "-pix_fmt", "rgba", "-f", "rawvideo", "pipe:1",
    ]);
    let mut writer = gif::writer(output, s, o.quality, g)?;
    let mut next = 0_usize;
    let mut previous = None;
    stream_frames(
        &mut cmd,
        s.width as usize * s.height as usize * 4,
        count + 3,
        g,
        |timestamp, pixels| {
            if previous.is_some_and(|t| timestamp + 0.000001 < t) {
                return Err("Video timestamps moved backwards.".into());
            }
            previous = Some(timestamp);
            let final_frame = timestamp + 0.000001 >= last;
            while next < count
                && (p.start + next as f64 / o.fps as f64 <= timestamp + 0.000001 || final_frame)
            {
                gif::append(&mut writer, s, pixels.clone(), p.delays[next], o.quality, g)?;
                next += 1;
            }
            Ok(next == count)
        },
    )?;
    let mut file = writer.finish().map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    g.check()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gif_timing_uses_cumulative_rounding_without_long_term_drift() {
        for fps in [1, 7, 24, 30] {
            let d = delays(60.0, fps).unwrap();
            assert_eq!(d.len(), 60 * fps as usize);
            assert!(d.iter().all(|v| *v > 0));
            assert_eq!(d.iter().map(|v| u64::from(*v)).sum::<u64>(), 6000);
        }
        assert!(delays(0.034, 30).is_err());
        assert_eq!(delays(0.3, 10).unwrap().len(), 3);
    }
    #[test]
    fn selected_timestamp_parser_rejects_missing_and_nonfinite_values() {
        assert_eq!(
            timing_line("[Parsed_showinfo] n: 2 pts: 120000 pts_time:0.12 fmt:rgba").unwrap(),
            Some(0.12)
        );
        assert!(timing_line("[Parsed_showinfo] n: 2 pts_time:NaN").is_err());
        assert!(
            timing_line("[Parsed_showinfo] color_range:unknown")
                .unwrap()
                .is_none()
        );
    }
}
