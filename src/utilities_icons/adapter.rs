//! TEST ONLY fixture adapter. Production uses the supervised icon host.
use super::super::model::*;
use polymath_icon_tools as icon_core;
use std::{
    io::{Seek, Write},
    sync::Arc,
};
pub struct Retained {
    pub source: Ticket,
    pub handle: u64,
    pub prepared: icon_core::Prepared,
}
pub struct UnavailableText;
impl icon_core::TextRasterizer for UnavailableText {
    fn rasterize(
        &self,
        _source: &icon_core::TextSource,
        _control: &dyn icon_core::Control,
    ) -> icon_core::Result<icon_core::GlyphRaster> {
        Err(icon_core::Error {
            class: "text-renderer-unavailable".into(),
            message: "The local letter and emoji renderer is not connected.".into(),
        })
    }
}
pub fn color(value: &str) -> Option<[u8; 4]> {
    icon_core::color(value).ok()
}
pub fn core_route(route: Route) -> icon_core::Route {
    match route {
        Route::Favicon => icon_core::Route::Favicon,
        Route::Ico => icon_core::Route::ImageToIco,
        Route::Text => icon_core::Route::TextFavicon,
        Route::App => icon_core::Route::AppIcon,
    }
}
pub fn options(request: &Request) -> icon_core::Options {
    let a = &request.artwork;
    icon_core::Options {
        shape: match a.shape {
            Shape::Square => icon_core::Shape::Square,
            Shape::Rounded => icon_core::Shape::Rounded,
            Shape::Circle => icon_core::Shape::Circle,
        },
        padding_percent: a.padding,
        fill_background: a.fill,
        background: a.background.clone(),
        site_name: a.site_name.clone(),
        sizes: a.ico_sizes.clone(),
    }
}
pub fn validate(request: &Request) -> Result<(), String> {
    options(request).validate().map_err(|e| e.message)?;
    if let Source::Text(t) = &request.source {
        icon_core::TextSource {
            text: t.text.clone(),
            weight: t.weight,
            color: t.color.clone(),
        }
        .validate()
        .map_err(|e| e.message)?;
    }
    if request.route == Route::Ico && request.artwork.ico_sizes.is_empty() {
        return Err("Select at least one icon size.".into());
    }
    Ok(())
}
fn filename(request: &Request) -> String {
    match request.route {
        Route::Ico => "favicon.ico".into(),
        Route::App => {
            let raw = match &request.source {
                Source::Image(image) => image.name.as_str(),
                Source::Text(_) => "text",
            };
            let leaf = raw.rsplit(['/', '\\']).next().unwrap_or("image");
            let stem = leaf.rsplit_once('.').map_or(leaf, |(stem, _)| stem);
            const SUFFIX: &str = "-app-icons.zip";
            let mut safe = String::new();
            for character in stem.chars().filter(|c| !c.is_control()) {
                if safe.len() + character.len_utf8() + SUFFIX.len() > 240 {
                    break;
                }
                safe.push(character);
            }
            let stem = safe;
            let stem = if stem.trim().is_empty() {
                "image"
            } else {
                stem.trim()
            };
            format!("{stem}-app-icons.zip")
        }
        _ => "favicons.zip".into(),
    }
}
pub fn prepare(
    intent: Intent,
    resolve_image: impl FnOnce(u64) -> Result<icon_core::Raster, String>,
    text_renderer: &dyn icon_core::TextRasterizer,
    control: &dyn icon_core::Control,
) -> Result<(Ticket, PreparedView, Retained), String> {
    let Intent::Prepare { ticket, request } = intent else {
        return Err("Expected icon preparation.".into());
    };
    validate(&request)?;
    let output_name = filename(&request);
    let opts = options(&request);
    let source = match request.source {
        Source::Image(image) => icon_core::Source::Image(resolve_image(image.token)?),
        Source::Text(text) => icon_core::Source::Text(icon_core::TextSource {
            text: text.text,
            weight: text.weight,
            color: text.color,
        }),
    };
    let prepared = icon_core::prepare(
        core_route(request.route),
        source,
        opts,
        text_renderer,
        control,
    )
    .map_err(|e| e.message)?;
    let preview = prepared
        .preview(PREVIEW_EDGE, control)
        .map_err(|e| e.message)?;
    let entries = prepared
        .entries()
        .iter()
        .map(|entry| {
            let kind = match entry.kind {
                icon_core::EntryKind::Png => EntryKind::Png,
                icon_core::EntryKind::Ico => EntryKind::Ico,
                icon_core::EntryKind::Manifest => EntryKind::Manifest,
                icon_core::EntryKind::Html => EntryKind::Html,
            };
            let opaque = !matches!(entry.variant, icon_core::Variant::Ordinary);
            Entry {
                name: entry.path.to_string(),
                kind,
                width: if kind == EntryKind::Png {
                    entry.edge
                } else {
                    None
                },
                height: if kind == EntryKind::Png {
                    entry.edge
                } else {
                    None
                },
                frames: {
                    let mut frames = if kind == EntryKind::Ico {
                        if request.route == Route::Ico {
                            prepared.options.sizes.clone()
                        } else {
                            vec![16, 32, 48]
                        }
                    } else {
                        Vec::new()
                    };
                    frames.sort_unstable();
                    frames
                },
                opaque,
            }
        })
        .collect();
    let view = PreparedView {
        handle: ticket.generation,
        preview: Pixels {
            width: preview.width,
            height: preview.height,
            rgba: preview.rgba,
        },
        entries,
        snippet: prepared.snippet.as_ref().map(|s| Arc::from(s.as_str())),
        manifest: prepared.manifest.as_ref().map(|s| Arc::from(s.as_str())),
        filename: output_name,
        notes: prepared.notes.clone(),
    };
    Ok((
        ticket,
        view,
        Retained {
            source: ticket,
            handle: ticket.generation,
            prepared,
        },
    ))
}
pub fn preview_member(
    retained: &Retained,
    intent: &Intent,
    control: &dyn icon_core::Control,
) -> Result<Pixels, String> {
    let (source, handle, target) = match intent {
        Intent::PreviewMember {
            source,
            handle,
            index,
            ..
        } => (*source, *handle, PreviewTarget::Entry(*index)),
        Intent::PreviewSize {
            source,
            handle,
            target,
            ..
        } => (*source, *handle, *target),
        _ => return Err("Expected an icon preview request.".into()),
    };
    if retained.source != source || retained.handle != handle {
        return Err("Update the icon result before previewing an output.".into());
    }
    let raster = match target {
        PreviewTarget::Entry(index) => {
            retained
                .prepared
                .preview_entry(index, PREVIEW_EDGE, control)
        }
        PreviewTarget::IcoFrame(size) | PreviewTarget::Appearance(size) => {
            retained.prepared.preview(u32::from(size), control)
        }
    }
    .map_err(|e| e.message)?;
    Ok(Pixels {
        width: raster.width,
        height: raster.height,
        rgba: raster.rgba,
    })
}
pub fn encode<W: Write + Seek>(
    retained: &Retained,
    intent: &Intent,
    mut writer: W,
    control: &dyn icon_core::Control,
) -> Result<W, String> {
    let Intent::Save {
        source,
        handle,
        format,
        ..
    } = intent
    else {
        return Err("Expected an explicit icon save request.".into());
    };
    if retained.source != *source || retained.handle != *handle {
        return Err("Update the icon result before saving.".into());
    }
    let route = retained.prepared.route;
    let permitted = match format {
        Export::Ico => route == icon_core::Route::ImageToIco,
        Export::Package => route != icon_core::Route::ImageToIco,
        Export::Manifest => matches!(
            route,
            icon_core::Route::Favicon | icon_core::Route::TextFavicon
        ),
    };
    if !permitted {
        return Err("This output format is not part of the selected icon package.".into());
    }
    if control.cancelled() {
        return Err("Icon export cancelled.".into());
    }
    match format {
        Export::Package => {
            return retained
                .prepared
                .write_package(writer, control)
                .map_err(|e| e.message);
        }
        Export::Ico => retained
            .prepared
            .write_ico(&mut writer, control)
            .map_err(|e| e.message)?,
        Export::Manifest => {
            let text = retained
                .prepared
                .manifest
                .as_ref()
                .ok_or_else(|| "This icon package has no manifest.".to_owned())?;
            writer
                .write_all(text.as_bytes())
                .map_err(|_| "Could not write the manifest.".to_owned())?;
        }
    }
    if control.cancelled() {
        return Err("Icon export cancelled.".into());
    }
    Ok(writer)
}

#[cfg(test)]
mod naming_tests {
    use super::*;
    #[test]
    fn multibyte_archive_suggestion_is_bounded_in_bytes_and_preserves_suffix() {
        let request = Request {
            route: Route::App,
            source: Source::Image(ImageDraft {
                token: 1,
                name: format!("{}.png", "界".repeat(200)),
                width: 1,
                height: 1,
            }),
            artwork: Artwork::default(),
        };
        let output = filename(&request);
        assert!(output.len() <= 240);
        assert!(output.ends_with("-app-icons.zip"));
        assert!(!output.contains('\u{fffd}'));
        assert!(output.starts_with('界'));
    }
}
