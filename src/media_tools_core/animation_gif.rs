use super::*;
use craft_gif::frames::{FrameError, FrameLimits};
use zip::write::SimpleFileOptions;
pub(super) fn error(e: String) -> FrameError {
    FrameError::Malformed(e)
}
pub(super) fn inspect(bytes: &[u8], g: &Guard<'_>) -> Result<GifInfo, String> {
    g.check()?;
    let parsed = craft_gif::scan(bytes, MAX_ANIMATION_SOURCES + 1)
        .ok_or("Choose a GIF87a/GIF89a animation.")?;
    if !parsed.complete || parsed.frames.is_empty() || parsed.frames.len() > MAX_ANIMATION_SOURCES {
        return Err("GIF must be complete and contain 1–1000 frames.".into());
    }
    let (w, h) = (u32::from(parsed.width), u32::from(parsed.height));
    if w == 0 || h == 0 || w > 16384 || h > 16384 || u64::from(w) * u64::from(h) > 16_000_000 {
        return Err("GIF canvas exceeds 16 million pixels or 16,384 pixels per edge.".into());
    }
    work_budget(w, h, parsed.frames.len())?;
    let mut at = 0_u64;
    let mut frames = Vec::with_capacity(parsed.frames.len());
    for (index, f) in parsed.frames.iter().enumerate() {
        g.check()?;
        if f.width == 0
            || f.height == 0
            || u32::from(f.left) + u32::from(f.width) > w
            || u32::from(f.top) + u32::from(f.height) > h
            || f.disposal > 3
        {
            return Err(
                "GIF contains an invalid frame rectangle or unsupported disposal method.".into(),
            );
        }
        frames.push(GifFrameInfo {
            index,
            delay_cs: f.delay_cs,
            timestamp_cs: at,
            left: f.left,
            top: f.top,
            width: f.width,
            height: f.height,
            disposal: f.disposal,
        });
        at = at
            .checked_add(u64::from(f.delay_cs))
            .ok_or("GIF duration overflowed.")?;
    }
    Ok(GifInfo {
        width: w,
        height: h,
        frame_count: frames.len(),
        duration_cs: at,
        loop_count: parsed.loop_count,
        frames,
    })
}
pub(super) fn summary(info: &GifInfo, mode: GifExtractMode) -> Result<AnimationSummary, String> {
    let (count, duration) = match mode {
        GifExtractMode::All => (info.frame_count, info.duration_cs),
        GifExtractMode::Current { index } => {
            let f = info
                .frames
                .get(index)
                .ok_or("Select a frame inside the GIF.")?;
            (1, u64::from(f.delay_cs))
        }
    };
    Ok(AnimationSummary {
        width: info.width,
        height: info.height,
        frame_count: count,
        duration_cs: duration,
        loop_forever: info.loop_count == Some(0),
        source_count: 1,
    })
}
pub(super) fn decode_limits(s: &AnimationSummary, count: usize) -> FrameLimits {
    let mut l = FrameLimits::default();
    l.max_frames = count;
    l.max_canvas_bytes = u64::from(s.width) * u64::from(s.height) * 4;
    l.max_decode_bytes = Some(192 * 1024 * 1024);
    l.max_bytes = MAX_WORK_PIXELS * 4;
    l.merge_identical = false;
    l
}
pub(super) fn preview_extract(
    path: &Path,
    mode: GifExtractMode,
    g: &Guard<'_>,
) -> Result<AnimationPreview, String> {
    let bytes = read_local(path, MAX_GIF_INPUT, g)?;
    let info = inspect(&bytes, g)?;
    let s = summary(&info, mode)?;
    let count = s.frame_count.min(MAX_PREVIEW_FRAMES);
    let mut frames = Vec::with_capacity(count);
    let limits = decode_limits(&s, info.frame_count);
    craft_gif::frames::visit_frames(
        &bytes,
        &limits,
        || g.check().map_err(error),
        |i, f| {
            let selected = match mode {
                GifExtractMode::All => i < count,
                GifExtractMode::Current { index } => i == index,
            };
            if selected {
                frames.push(
                    preview_frame(&s, count, i, info.frames[i].delay_cs, f.rgba, g)
                        .map_err(error)?,
                );
            }
            Ok(())
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(AnimationPreview {
        truncated: count < s.frame_count,
        summary: s,
        frames,
    })
}
pub(super) fn extract(
    source: &Path,
    mode: GifExtractMode,
    staged: &Path,
    g: &Guard<'_>,
) -> Result<AnimationSummary, String> {
    let bytes = read_local(source, MAX_GIF_INPUT, g)?;
    let info = inspect(&bytes, g)?;
    let s = summary(&info, mode)?;
    let limits = decode_limits(&s, info.frame_count);
    match mode {
        GifExtractMode::Current { index } => {
            let mut output = LimitedFile::new(staged, g)?;
            craft_gif::frames::visit_frames(
                &bytes,
                &limits,
                || g.check().map_err(error),
                |i, f| {
                    if i == index {
                        write_png(&mut output, s.width, s.height, &f.rgba).map_err(error)?;
                    }
                    Ok(())
                },
            )
            .map_err(|e| e.to_string())?;
            output.flush().map_err(|e| e.to_string())?;
        }
        GifExtractMode::All => {
            let mut zip = zip::ZipWriter::new(LimitedFile::new(staged, g)?);
            let mut records = Vec::with_capacity(info.frame_count);
            craft_gif::frames::visit_frames(
                &bytes,
                &limits,
                || g.check().map_err(error),
                |i, f| {
                    let filename = format!("frames/frame-{:06}.png", i + 1);
                    zip.start_file(
                        &filename,
                        SimpleFileOptions::default()
                            .compression_method(zip::CompressionMethod::Stored),
                    )
                    .map_err(|e| error(e.to_string()))?;
                    write_png(&mut zip, s.width, s.height, &f.rgba).map_err(error)?;
                    let mut record =
                        serde_json::to_value(&info.frames[i]).map_err(|e| error(e.to_string()))?;
                    record["filename"] = serde_json::Value::String(filename);
                    records.push(record);
                    Ok(())
                },
            )
            .map_err(|e| e.to_string())?;
            let manifest = serde_json::json!({"version":1,"source":{"filename":source.file_name().map(|v|v.to_string_lossy()).unwrap_or_default(),"size_bytes":bytes.len()},"width":info.width,"height":info.height,"loop_count":info.loop_count,"frames":records});
            zip.start_file(
                "manifest.json",
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
            )
            .map_err(|e| e.to_string())?;
            serde_json::to_writer_pretty(&mut zip, &manifest).map_err(|e| e.to_string())?;
            let mut file = zip.finish().map_err(|e| e.to_string())?;
            file.flush().map_err(|e| e.to_string())?;
        }
    }
    g.check()?;
    Ok(s)
}
pub(super) fn writer<'a, 'g>(
    path: &Path,
    s: &AnimationSummary,
    quality: GifQuality,
    g: &'a Guard<'g>,
) -> Result<craft_gif::write::AnimationWriter<LimitedFile<'a, 'g>>, String> {
    craft_gif::write::AnimationWriter::new(
        LimitedFile::new(path, g)?,
        s.width,
        s.height,
        craft_gif::write::Options {
            loop_forever: s.loop_forever,
            disposal: craft_gif::write::Disposal::Keep,
            speed: quality.speed(),
        },
    )
    .map_err(|e| e.to_string())
}
pub(super) fn append<W: Write>(
    writer: &mut craft_gif::write::AnimationWriter<W>,
    s: &AnimationSummary,
    pixels: Vec<u8>,
    delay_cs: u16,
    quality: GifQuality,
    g: &Guard<'_>,
) -> Result<(), String> {
    g.check()?;
    let prepared = craft_gif::write::prepare_frame(s.width, s.height, pixels, quality.speed())
        .map_err(|e| e.to_string())?;
    g.check()?;
    writer
        .write_prepared_frame(prepared, delay_cs)
        .map_err(|e| e.to_string())?;
    g.check()
}
