//! Native adapters retained from the four upstream desktop hosts.

pub fn images(ctx: &egui::Context) -> lightcraft_ui_egui::Services {
    use lightcraft_ui_egui::pick::{PickKind, PickRequest};
    let wake = ctx.clone();
    lightcraft_ui_egui::Services {
        picker: Some(Box::new(move |request: PickRequest| {
            let (tx, rx) = std::sync::mpsc::channel();
            let wake = wake.clone();
            std::thread::Builder::new()
                .name("Polymath image picker".into())
                .spawn(move || {
                    let mut dialog = rfd::FileDialog::new();
                    if let Some(title) = request.title {
                        dialog = dialog.set_title(title);
                    }
                    if let Some((name, extensions)) = request.filter {
                        dialog = dialog.add_filter(name, extensions);
                    }
                    if let Some(name) = request.file_name {
                        dialog = dialog.set_file_name(name);
                    }
                    let chosen = match request.kind {
                        PickKind::Files => dialog.pick_files().unwrap_or_default(),
                        PickKind::File => dialog.pick_file().into_iter().collect(),
                        PickKind::Folder => dialog.pick_folder().into_iter().collect(),
                        PickKind::Save => dialog.save_file().into_iter().collect(),
                    };
                    let _ = tx.send(
                        chosen
                            .into_iter()
                            .map(|p| p.to_string_lossy().into_owned())
                            .collect(),
                    );
                    wake.request_repaint();
                })
                .map_err(|e| format!("Could not open the image file picker: {e}"))?;
            Ok(rx)
        })),
        pick_files: Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter("Images", crate::workspace::IMAGE_EXTENSIONS)
                .pick_files()
                .unwrap_or_default()
                .into_iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect()
        })),
        pick_folder: Some(Box::new(|| {
            rfd::FileDialog::new()
                .set_title("Choose an image library")
                .pick_folder()
                .map(|p| p.to_string_lossy().into_owned())
        })),
        write_shared: Some(std::sync::Arc::new(lightcraft_engine::export::write_file)),
        write: Some(Box::new(lightcraft_engine::export::write_file)),
        png: Some(Box::new(|image: &lightcraft_raster::Rgba8| {
            lightcraft_codecs::encode_png(
                &lightcraft_codecs::EncodeImage::rgba8(image),
                &lightcraft_codecs::EncodeMeta::default(),
            )
            .unwrap_or_default()
        })),
        ..Default::default()
    }
}
pub fn writer(host: &crate::file_dialogs::Hook) -> wordcraft_ui_egui::Services {
    wordcraft_ui_egui::Services {
        print: Some(craft::print::spool::Spool::new(host.jobs_shared().clone())),
        ..Default::default()
    }
}

pub fn sheets(_ctx: &egui::Context) -> gridcraft_ui_egui::Services {
    // Keep the owner alive: X11/Wayland serve clipboard data from this handle.
    let mut clipboard: Option<arboard::Clipboard> = None;
    let services = gridcraft_ui_egui::Services {
        copy_html: Some(Box::new(move |html, text| {
            if clipboard.is_none() {
                clipboard = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
            }
            clipboard
                .as_mut()
                .ok_or("clipboard unavailable")?
                .set_html(html, Some(text))
                .map_err(|e| e.to_string())
        })),
        pick_open: Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter(
                    "Spreadsheets",
                    &[
                        "xlsx", "xlsm", "xltx", "xltm", "xlsb", "ods", "csv", "tsv", "txt", "json",
                    ],
                )
                .add_filter("Excel Workbook", &["xlsx", "xlsm", "xltx", "xltm"])
                .add_filter("Excel Binary Workbook (data import)", &["xlsb"])
                .add_filter("OpenDocument Spreadsheet (data import)", &["ods"])
                .add_filter("CSV", &["csv"])
                .pick_file()
                .and_then(|p| p.to_str().map(str::to_string))
        })),
        pick_picture: Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter("Pictures (PNG, JPEG)", &["png", "jpg", "jpeg"])
                .pick_file()
                .and_then(|p| p.to_str().map(str::to_string))
        })),
        pick_save: Some(Box::new(|suggested: &str| {
            let stem = std::path::Path::new(suggested)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Book1")
                .to_string();
            rfd::FileDialog::new()
                .set_file_name(format!("{stem}.xlsx"))
                .add_filter("Excel Workbook (.xlsx)", &["xlsx"])
                .add_filter("CSV UTF-8 (.csv)", &["csv"])
                .add_filter("Web Page (.html)", &["html"])
                .save_file()
                .and_then(|p| p.to_str().map(str::to_string))
        })),
        ..Default::default()
    };
    #[cfg(target_os = "android")]
    let services = {
        let mut services = services;
        let inbox = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        services.inbox = Some(inbox.clone());
        let wake = _ctx.clone();
        services.open_async = Some(Box::new(move || {
            android_pick_bytes(inbox.clone(), wake.clone(), "Spreadsheets")
        }));
        let wake = _ctx.clone();
        services.pick_picture_async = Some(Box::new(move |inbox| {
            android_pick_bytes(inbox, wake.clone(), "Images")
        }));
        services.pick_open = None;
        services.pick_picture = None;
        services
    };
    services
}

pub fn slides(_ctx: &egui::Context) -> deckcraft_ui_egui::Services {
    let mut clipboard: Option<arboard::Clipboard> = None;
    let services = deckcraft_ui_egui::Services {
        pick_open: Some(Box::new(|purpose: &str| {
            let d = rfd::FileDialog::new();
            let d = match purpose {
                "picture" => d.add_filter(
                    "Pictures",
                    &["png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff"],
                ),
                "audio" => d.add_filter(
                    "Audio",
                    &[
                        "wav", "mp3", "m4a", "m4b", "aac", "flac", "ogg", "oga", "opus", "aif",
                        "aiff", "aifc", "caf", "wma", "weba", "mka",
                    ],
                ),
                "video" => d.add_filter("Video", &["mp4", "m4v", "mov", "webm", "mkv", "wmv"]),
                "theme" => d.add_filter(
                    "Themes and presentations",
                    &["thmx", "pptx", "potx", "ppsx"],
                ),
                _ => d
                    .add_filter(
                        "Presentations",
                        &[
                            "deckcraft",
                            "slidecraft",
                            "pptx",
                            "potx",
                            "ppsx",
                            "ppt",
                            "pot",
                            "pps",
                        ],
                    )
                    .add_filter("Polymath Slides", &["deckcraft", "slidecraft"])
                    .add_filter("PowerPoint", &["pptx", "potx", "ppsx"])
                    .add_filter("PowerPoint 97–2003", &["ppt", "pot", "pps"])
                    .add_filter("Outline", &["txt", "md"]),
            };
            d.pick_file().map(|p| p.to_string_lossy().to_string())
        })),
        pick_save: Some(Box::new(|name: &str| {
            rfd::FileDialog::new()
                .set_file_name(name)
                .save_file()
                .map(|p| p.to_string_lossy().to_string())
        })),
        read: Some(Box::new(|p: &str| {
            std::fs::read(p).map_err(|e| e.to_string())
        })),
        write: Some(Box::new(|p: &str, b: &[u8]| {
            std::fs::write(p, b).map_err(|e| e.to_string())
        })),
        clipboard_image: Some(Box::new(|| {
            let mut cb = arboard::Clipboard::new().ok()?;
            let img = cb.get_image().ok()?;
            let rgba = image::RgbaImage::from_raw(
                img.width as u32,
                img.height as u32,
                img.bytes.into_owned(),
            )?;
            let mut out = Vec::new();
            rgba.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
                .ok()?;
            Some(out)
        })),
        clipboard_html: Some(Box::new(|| {
            let mut clipboard = arboard::Clipboard::new().ok()?;
            let html = clipboard.get().html().ok()?;
            let html = html.trim();
            (!html.is_empty()).then(|| html.to_owned())
        })),
        clipboard_set_html: Some(Box::new(move |html, text| {
            if clipboard.is_none() {
                clipboard = arboard::Clipboard::new().ok();
            }
            clipboard
                .as_mut()
                .is_some_and(|clipboard| clipboard.set_html(html, Some(text)).is_ok())
        })),
        // Media is mixed and clocked by the output device; `DECKCRAFT_NO_AUDIO` plays silently.
        audio_out: std::env::var_os("DECKCRAFT_NO_AUDIO").is_none().then(|| {
            Box::new(crate::audio::CpalOut::default()) as Box<dyn deckcraft_media::AudioOut>
        }),
        ..Default::default()
    };
    #[cfg(target_os = "android")]
    let services = {
        let mut services = services;
        let inbox = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        services.inbox = Some(inbox.clone());
        let wake = _ctx.clone();
        services.open_async = Some(Box::new(move |purpose, id| {
            android_pick_slides(inbox.clone(), wake.clone(), purpose.to_owned(), id)
        }));
        services.pick_open = None;
        services
    };
    services
}

#[cfg(target_os = "android")]
fn android_pick_slides(
    inbox: deckcraft_ui_egui::Inbox,
    ctx: egui::Context,
    purpose: String,
    id: u64,
) {
    use deckcraft_ui_egui::{InboxEvent, InboxFile};
    let worker_inbox = inbox.clone();
    let wake = ctx.clone();
    let started = std::thread::Builder::new()
        .name("Android Slides picker".into())
        .spawn(move || {
            let dialog = rfd::FileDialog::new().set_title(match purpose.as_str() {
                "picture" => "Choose a picture",
                "audio" => "Choose audio",
                "video" => "Choose a video",
                _ => "Choose a presentation",
            });
            let event = dialog
                .pick_file()
                .and_then(|path| {
                    std::fs::read(&path).ok().map(|bytes| InboxFile {
                        id,
                        name: path.to_string_lossy().into_owned(),
                        bytes,
                    })
                })
                .map(InboxEvent::File)
                .unwrap_or(InboxEvent::Cancelled { id });
            if let Ok(mut events) = worker_inbox.lock() {
                events.push(event);
            }
            wake.request_repaint();
        });
    if started.is_err() {
        if let Ok(mut events) = inbox.lock() {
            events.push(InboxEvent::Cancelled { id });
        }
        ctx.request_repaint();
    }
}

#[cfg(target_os = "android")]
fn android_pick_bytes(
    inbox: std::sync::Arc<std::sync::Mutex<Vec<(String, Vec<u8>)>>>,
    ctx: egui::Context,
    title: &'static str,
) {
    // The Android Activity must remain free to pause/resume while its system picker is open.
    let _ = std::thread::Builder::new()
        .name("Android editor picker".into())
        .spawn(move || {
            if let Some(path) = rfd::FileDialog::new().set_title(title).pick_file() {
                if let Ok(bytes) = std::fs::read(&path) {
                    if let Ok(mut files) = inbox.lock() {
                        files.push((path.to_string_lossy().into_owned(), bytes));
                    }
                }
            }
            ctx.request_repaint();
        });
}

/// Install the shared upstream UI runtime once for the combined native window.
pub fn install_runtime(ctx: &egui::Context) -> Result<(), String> {
    use craft::platform::clipboard::{Clipboard, ClipboardImage, SystemClipboard};
    use craft::ui::{InstallSpec, shell::embed};
    let decode = |bytes: &[u8]| -> Option<ClipboardImage> {
        let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .ok()?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(128 * 1024 * 1024);
        decoder.limits(limits);
        let rgba = decoder.decode().ok()?.to_rgba8();
        Some(ClipboardImage {
            width: rgba.width(),
            height: rgba.height(),
            rgba: rgba.into_raw(),
        })
    };
    let spec = InstallSpec::new(
        craft::host::target::ShellInfo::current(),
        std::sync::Arc::new(craft::window::system::SystemWindows),
    )
    .app_id("local.polymath.app")
    .clipboard(Clipboard::new(SystemClipboard::new().decoder(decode)));
    embed::install(
        ctx,
        spec,
        &wordcraft_ui_egui::ui_fonts(wordcraft_ui_egui::i18n::Lang::from_pref("en")),
    )
    .map(|_| ())
    .map_err(|error| format!("Could not initialize Polymath's UI runtime: {error}"))
}
