//! Local image tasks. One worker processes one source at a time; originals stay intact.
use crate::{image_tools_core as core, ui_kit};
use egui::{RichText, vec2};
#[path = "image_tools_config.rs"]
mod configuration;
#[path = "image_tools_presentation.rs"]
mod presentation;
use presentation::metadata_rows;
#[path = "image_tools_export.rs"]
mod export_worker;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Convert,
    Resize,
    Crop,
    Rotate,
    Flip,
    Watermark,
    Metadata,
    Dimensions,
    RemoveMetadata,
    Grayscale,
    Invert,
    Threshold,
    Posterize,
    Solarize,
    Blur,
    EdgeDetection,
    Emboss,
    Pixelate,
    Sharpen,
    Sepia,
    Duotone,
    Colorize,
    Gamma,
    HueShift,
    Vignette,
    FilmGrain,
    PencilSketch,
    Halftone,
}

impl Kind {
    fn is_effect(self) -> bool {
        matches!(
            self,
            Self::Grayscale
                | Self::Invert
                | Self::Threshold
                | Self::Posterize
                | Self::Solarize
                | Self::Blur
                | Self::EdgeDetection
                | Self::Emboss
                | Self::Pixelate
                | Self::Sharpen
                | Self::Sepia
                | Self::Duotone
                | Self::Colorize
                | Self::Gamma
                | Self::HueShift
                | Self::Vignette
                | Self::FilmGrain
                | Self::PencilSketch
                | Self::Halftone
        )
    }
}

struct Preset {
    id: &'static str,
    name: &'static str,
    group: &'static str,
    description: &'static str,
    kind: Kind,
    source: Option<&'static str>,
    format: Option<core::OutputFormat>,
    batch: bool,
}

macro_rules! preset {
    ($id:literal,$name:literal,$group:literal,$detail:literal,$kind:ident,$source:expr,$format:expr,$batch:expr) => {
        Preset {
            id: $id,
            name: $name,
            group: $group,
            description: $detail,
            kind: Kind::$kind,
            source: $source,
            format: $format,
            batch: $batch,
        }
    };
}
const PRESETS: &[Preset] = &[
    preset!(
        "image-convert",
        "Convert image",
        "Convert",
        "Convert local images into PNG, JPEG, WebP or AVIF copies.",
        Convert,
        None,
        None,
        true
    ),
    preset!(
        "batch-convert",
        "Batch convert",
        "Convert",
        "Convert an ordered queue into copies or a ZIP archive.",
        Convert,
        None,
        None,
        true
    ),
    preset!(
        "jpg-to-png",
        "JPEG to PNG",
        "Convert",
        "Re-encode a JPEG as a PNG image.",
        Convert,
        Some("JPEG"),
        Some(core::OutputFormat::Png),
        true
    ),
    preset!(
        "jpg-to-webp",
        "JPEG to WebP",
        "Convert",
        "Re-encode a JPEG as a WebP image.",
        Convert,
        Some("JPEG"),
        Some(core::OutputFormat::WebP),
        true
    ),
    preset!(
        "png-to-jpg",
        "PNG to JPEG",
        "Convert",
        "Flatten transparency onto your chosen background.",
        Convert,
        Some("PNG"),
        Some(core::OutputFormat::Jpeg),
        true
    ),
    preset!(
        "png-to-webp",
        "PNG to WebP",
        "Convert",
        "Keep transparent pixels when converting PNG.",
        Convert,
        Some("PNG"),
        Some(core::OutputFormat::WebP),
        true
    ),
    preset!(
        "webp-to-jpg",
        "WebP to JPEG",
        "Convert",
        "Flatten transparency onto your chosen background.",
        Convert,
        Some("WebP"),
        Some(core::OutputFormat::Jpeg),
        true
    ),
    preset!(
        "webp-to-png",
        "WebP to PNG",
        "Convert",
        "Convert WebP to a transparency-capable PNG.",
        Convert,
        Some("WebP"),
        Some(core::OutputFormat::Png),
        true
    ),
    preset!(
        "bmp-to-png",
        "BMP to PNG",
        "Convert",
        "Convert a BMP image into PNG.",
        Convert,
        Some("BMP"),
        Some(core::OutputFormat::Png),
        true
    ),
    preset!(
        "avif-to-jpg",
        "AVIF to JPEG",
        "Convert",
        "Decode AVIF and export an 8-bit JPEG copy.",
        Convert,
        Some("AVIF"),
        Some(core::OutputFormat::Jpeg),
        true
    ),
    preset!(
        "avif-to-png",
        "AVIF to PNG",
        "Convert",
        "Decode AVIF and export an 8-bit PNG copy.",
        Convert,
        Some("AVIF"),
        Some(core::OutputFormat::Png),
        true
    ),
    preset!(
        "image-resize",
        "Resize image",
        "Transform",
        "Fit within a box or set exact pixel dimensions.",
        Resize,
        None,
        None,
        false
    ),
    preset!(
        "batch-resize",
        "Batch resize",
        "Transform",
        "Apply one resize rule to every queued image.",
        Resize,
        None,
        None,
        true
    ),
    preset!(
        "image-crop",
        "Crop image",
        "Transform",
        "Choose an exact pixel rectangle after orientation.",
        Crop,
        None,
        None,
        false
    ),
    preset!(
        "batch-crop",
        "Batch crop",
        "Transform",
        "Crop each image to a centered aspect ratio.",
        Crop,
        None,
        None,
        true
    ),
    preset!(
        "image-rotate",
        "Rotate image",
        "Transform",
        "Rotate a copy by 90, 180 or 270 degrees.",
        Rotate,
        None,
        None,
        false
    ),
    preset!(
        "batch-rotate",
        "Batch rotate",
        "Transform",
        "Rotate the queued images without modifying sources.",
        Rotate,
        None,
        None,
        true
    ),
    preset!(
        "image-flip",
        "Flip image",
        "Transform",
        "Mirror pixels horizontally or vertically.",
        Flip,
        None,
        None,
        false
    ),
    preset!(
        "image-watermark",
        "Text watermark",
        "Transform",
        "Add a positioned text mark to an image copy.",
        Watermark,
        None,
        None,
        true
    ),
    preset!(
        "image-metadata",
        "Image metadata",
        "Inspect & privacy",
        "Inspect dimensions, format and metadata block sizes.",
        Metadata,
        None,
        None,
        false
    ),
    preset!(
        "image-dimensions",
        "Image dimensions",
        "Inspect & privacy",
        "Read source and orientation-adjusted pixel dimensions.",
        Dimensions,
        None,
        None,
        false
    ),
    preset!(
        "remove-metadata",
        "Remove metadata",
        "Inspect & privacy",
        "Re-encode without EXIF, XMP or ICC metadata.",
        RemoveMetadata,
        None,
        None,
        true
    ),
    preset!(
        "grayscale-image",
        "Grayscale image",
        "Effects",
        "Turn color into weighted grayscale while keeping transparency.",
        Grayscale,
        None,
        None,
        true
    ),
    preset!(
        "invert-image",
        "Invert image",
        "Effects",
        "Create a color negative while keeping transparency.",
        Invert,
        None,
        None,
        true
    ),
    preset!(
        "threshold-image",
        "Threshold image",
        "Effects",
        "Split image brightness into black and white at a chosen cutoff.",
        Threshold,
        None,
        None,
        true
    ),
    preset!(
        "posterize-image",
        "Posterize image",
        "Effects",
        "Reduce each color channel to evenly spaced levels.",
        Posterize,
        None,
        None,
        true
    ),
    preset!(
        "solarize-image",
        "Solarize image",
        "Effects",
        "Invert color channels at or above a chosen cutoff.",
        Solarize,
        None,
        None,
        true
    ),
    preset!(
        "blur-image",
        "Blur image",
        "Effects",
        "Soften the whole image with an adjustable Gaussian blur.",
        Blur,
        None,
        None,
        true
    ),
    preset!(
        "edge-detection",
        "Edge detection",
        "Effects",
        "Trace brightness changes as light outlines on a dark background.",
        EdgeDetection,
        None,
        None,
        true
    ),
    preset!(
        "emboss-image",
        "Emboss image",
        "Effects",
        "Create a raised-relief effect with neutral-gray shading.",
        Emboss,
        None,
        None,
        true
    ),
    preset!(
        "pixel-art-maker",
        "Pixelate image",
        "Effects",
        "Make square color blocks across the whole image.",
        Pixelate,
        None,
        None,
        true
    ),
    preset!(
        "sharpen-image",
        "Sharpen image",
        "Effects",
        "Increase edge contrast with adjustable strength.",
        Sharpen,
        None,
        None,
        true
    ),
    preset!(
        "sepia-filter",
        "Sepia filter",
        "Effects",
        "Give the image warm brown tones.",
        Sepia,
        None,
        None,
        true
    ),
    preset!(
        "duotone-generator",
        "Duotone",
        "Effects",
        "Map shadows and highlights to two chosen colors.",
        Duotone,
        None,
        None,
        true
    ),
    preset!(
        "colorize-image",
        "Colorize image",
        "Effects",
        "Map light and dark detail from black to a chosen tint.",
        Colorize,
        None,
        None,
        true
    ),
    preset!(
        "gamma-correction",
        "Gamma correction",
        "Effects",
        "Adjust midtone brightness without moving black and white endpoints.",
        Gamma,
        None,
        None,
        true
    ),
    preset!(
        "hue-shift",
        "Hue shift",
        "Effects",
        "Rotate colors around the hue wheel.",
        HueShift,
        None,
        None,
        true
    ),
    preset!(
        "vignette-effect",
        "Vignette",
        "Effects",
        "Darken the edges around a clear center.",
        Vignette,
        None,
        None,
        true
    ),
    preset!(
        "film-grain",
        "Film grain",
        "Effects",
        "Add repeatable monochrome grain with adjustable intensity.",
        FilmGrain,
        None,
        None,
        true
    ),
    preset!(
        "photo-to-sketch",
        "Pencil sketch",
        "Effects",
        "Turn brightness edges into dark lines on a light background.",
        PencilSketch,
        None,
        None,
        true
    ),
    preset!(
        "halftone-generator",
        "Halftone",
        "Effects",
        "Recreate tone with a grid of black dots.",
        Halftone,
        None,
        None,
        true
    ),
];

struct Entry {
    path: PathBuf,
    status: String,
    output: Option<PathBuf>,
    warnings: Vec<String>,
}
struct PreviewState {
    before: egui::TextureHandle,
    after: Option<egui::TextureHandle>,
    metadata: core::Metadata,
    width: u32,
    height: u32,
    warnings: Vec<String>,
}
enum Event {
    Picked(Vec<PathBuf>),
    Original {
        preview: core::Preview,
        metadata: core::Metadata,
    },
    Preview {
        processed: core::Processed,
    },
    Started(usize),
    Saved {
        index: usize,
        path: PathBuf,
        warnings: Vec<String>,
    },
    Failed {
        index: Option<usize>,
        error: String,
    },
    Done,
}
struct Job {
    receiver: mpsc::Receiver<Event>,
    cancel: Arc<AtomicBool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PreviewView {
    Original,
    Result,
    Compare,
}

pub(crate) struct ImageTools {
    selected: Option<usize>,
    query: String,
    library_group: String,
    queue: Vec<Entry>,
    active: usize,
    options: core::Options,
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    fit: bool,
    percent_mode: bool,
    percent: f64,
    convert_resize: bool,
    straighten: bool,
    degrees: f64,
    rotate_flip: usize,
    rotation: usize,
    vertical: bool,
    watermark: String,
    watermark_size: u32,
    watermark_color: [u8; 4],
    watermark_position: usize,
    watermark_margin: u32,
    preview: Option<PreviewState>,
    preview_view: PreviewView,
    notice: Option<String>,
    job: Option<Job>,
    dirty: bool,
    archive: bool,
    crop_ratio: usize,
    ratio_width: u32,
    ratio_height: u32,
    threshold_cutoff: u8,
    posterize_levels: u16,
    solarize_cutoff: u8,
    blur_radius: u8,
    pixel_block_size: u16,
    gamma_hundredths: u16,
    hue_degrees: i16,
    vignette_size: u8,
    grain_amount: u8,
    grain_seed: u32,
    sketch_strength: u8,
    halftone_size: u8,
    shadow_color: [u8; 3],
    highlight_color: [u8; 3],
    tint_color: [u8; 3],
    shadow_hex: String,
    highlight_hex: String,
    tint_hex: String,
}

impl Default for ImageTools {
    fn default() -> Self {
        Self {
            selected: None,
            query: String::new(),
            library_group: String::new(),
            queue: Vec::new(),
            active: 0,
            options: core::Options::default(),
            width: 1200,
            height: 800,
            x: 0,
            y: 0,
            fit: true,
            percent_mode: false,
            percent: 50.0,
            convert_resize: false,
            straighten: false,
            degrees: 0.0,
            rotate_flip: 0,
            rotation: 0,
            vertical: false,
            watermark: "Polymath".into(),
            watermark_size: 32,
            watermark_color: [255, 255, 255, 200],
            watermark_position: 4,
            watermark_margin: 24,
            preview: None,
            preview_view: PreviewView::Result,
            notice: None,
            job: None,
            dirty: false,
            archive: false,
            crop_ratio: 0,
            ratio_width: 4,
            ratio_height: 3,
            threshold_cutoff: 128,
            posterize_levels: 4,
            solarize_cutoff: 128,
            blur_radius: 6,
            pixel_block_size: 12,
            gamma_hundredths: 100,
            hue_degrees: 90,
            vignette_size: 60,
            grain_amount: 25,
            grain_seed: 1,
            sketch_strength: 5,
            halftone_size: 10,
            shadow_color: [17, 17, 17],
            highlight_color: [255, 216, 77],
            tint_color: [40, 117, 138],
            shadow_hex: "#111111".into(),
            highlight_hex: "#FFD84D".into(),
            tint_hex: "#28758A".into(),
        }
    }
}
impl Drop for ImageTools {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
}

impl ImageTools {
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn dirty(&self) -> bool {
        self.dirty || self.is_busy()
    }
    pub fn inspect(&self) -> serde_json::Value {
        serde_json::json!({"tool":self.selected.map(|i|PRESETS[i].id),"busy":self.is_busy(),"dirty":self.dirty(),
            "queue":self.queue.iter().map(|e|serde_json::json!({"name":file_name(&e.path),"status":e.status,"output":e.output.as_ref().map(|p|file_name(p))})).collect::<Vec<_>>(),
            "active":self.active,"preview":self.preview.is_some(),"notice":self.notice,
            "parameters":{"effect_strength":self.options.effect_strength,"blur_radius":self.blur_radius,"pixel_block_size":self.pixel_block_size,
"gamma_hundredths":self.gamma_hundredths,"hue_degrees":self.hue_degrees,"vignette_size":self.vignette_size,"grain_amount":self.grain_amount,"grain_seed":self.grain_seed,"sketch_strength":self.sketch_strength,"halftone_size":self.halftone_size,"shadow_color":self.shadow_color,"highlight_color":self.highlight_color,"tint_color":self.tint_color}})
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        let events: Vec<_> = self
            .job
            .as_ref()
            .map(|j| j.receiver.try_iter().collect())
            .unwrap_or_default();
        for event in events {
            match event {
                Event::Picked(paths) => {
                    if self.queue.len() + paths.len() > core::MAX_BATCH_INPUTS {
                        self.notice = Some("Choose at most 64 images in total.".into());
                    } else {
                        for path in paths {
                            if !self.queue.iter().any(|e| e.path == path) {
                                self.queue.push(Entry {
                                    path,
                                    status: "Ready".into(),
                                    output: None,
                                    warnings: Vec::new(),
                                });
                                self.dirty = true;
                            }
                        }
                    }
                }
                Event::Original { preview, metadata } => {
                    self.preview = Some(PreviewState {
                        before: texture(ctx, "image-tools-before", preview),
                        after: None,
                        width: metadata.oriented_width,
                        height: metadata.oriented_height,
                        metadata,
                        warnings: Vec::new(),
                    });
                }
                Event::Preview { mut processed } => {
                    self.preview_view = if self
                        .selected
                        .is_some_and(|i| PRESETS[i].kind == Kind::Crop && !PRESETS[i].batch)
                    {
                        PreviewView::Original
                    } else {
                        PreviewView::Result
                    };
                    processed.output = None;
                    if let Some(preview) = &mut self.preview {
                        preview.after = if self.selected.is_some_and(|i| {
                            matches!(PRESETS[i].kind, Kind::Metadata | Kind::Dimensions)
                        }) {
                            None
                        } else {
                            Some(texture(ctx, "image-tools-after", processed.preview))
                        };
                        preview.metadata = processed.metadata;
                        preview.width = processed.output_width;
                        preview.height = processed.output_height;
                        preview.warnings = processed.warnings;
                    }
                }
                Event::Started(i) => {
                    if let Some(e) = self.queue.get_mut(i) {
                        e.status = "Processing…".into();
                    }
                }
                Event::Saved {
                    index,
                    path,
                    warnings,
                } => {
                    if let Some(e) = self.queue.get_mut(index) {
                        e.status = if warnings.is_empty() {
                            "Saved".into()
                        } else {
                            format!("Saved · {} notes", warnings.len())
                        };
                        e.output = Some(path);
                        e.warnings = warnings;
                    }
                }
                Event::Failed { index, error } => {
                    if let Some(e) = index.and_then(|i| self.queue.get_mut(i)) {
                        e.status = error;
                    } else {
                        self.notice = Some(error);
                    }
                }
                Event::Done => {
                    self.job = None;
                    for e in &mut self.queue {
                        if e.status == "Processing…" {
                            e.status = "Not exported · task ended".into();
                        }
                    }
                    if !self.queue.is_empty() && self.queue.iter().all(|e| e.output.is_some()) {
                        self.dirty = false;
                    }
                }
            }
            ctx.request_repaint();
        }
        if self.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    fn spawn(
        &mut self,
        ctx: &egui::Context,
        work: impl FnOnce(mpsc::SyncSender<Event>, Arc<AtomicBool>) + Send + 'static,
    ) {
        if self.is_busy() {
            return;
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("polymath-image-tools".into())
            .spawn(move || {
                work(tx.clone(), flag);
                let _ = tx.send(Event::Done);
                wake.request_repaint();
            }) {
            Ok(_) => {
                self.job = Some(Job {
                    receiver: rx,
                    cancel,
                })
            }
            Err(e) => self.notice = Some(format!("Could not start image task: {e}")),
        }
    }
    fn prepared(&self) -> core::Options {
        let mut options = self.options.clone();
        let Some(i) = self.selected else {
            return options;
        };
        let p = &PRESETS[i];
        if let Some(format) = p.format {
            options.format = format;
        }
        options.convert_resize = if p.kind == Kind::Convert && self.convert_resize {
            Some(core::ResizeSpec {
                width: self.width,
                height: self.height,
                mode: if self.fit {
                    core::ResizeMode::Fit
                } else {
                    core::ResizeMode::Exact
                },
            })
        } else {
            None
        };
        options.flip = if p.kind == Kind::Rotate {
            match self.rotate_flip {
                1 => Some(core::Flip::Horizontal),
                2 => Some(core::Flip::Vertical),
                _ => None,
            }
        } else {
            None
        };
        options.operation = match p.kind {
            Kind::Convert => core::Operation::Convert,
            Kind::Resize if self.percent_mode => core::Operation::ResizePercent {
                percent: self.percent,
            },
            Kind::Resize => core::Operation::Resize {
                width: self.width,
                height: self.height,
                mode: if self.fit {
                    core::ResizeMode::Fit
                } else {
                    core::ResizeMode::Exact
                },
            },
            Kind::Crop if p.batch => core::Operation::CropRatio {
                numerator: self.ratio_width,
                denominator: self.ratio_height,
            },
            Kind::Crop => core::Operation::Crop {
                x: self.x,
                y: self.y,
                width: self.width,
                height: self.height,
            },
            Kind::Rotate if self.straighten => core::Operation::RotateAngle {
                degrees: self.degrees,
            },
            Kind::Rotate => core::Operation::Rotate(match self.rotation {
                1 => core::Rotation::HalfTurn,
                2 => core::Rotation::Clockwise270,
                _ => core::Rotation::Clockwise90,
            }),
            Kind::Flip => core::Operation::Flip(if self.vertical {
                core::Flip::Vertical
            } else {
                core::Flip::Horizontal
            }),
            Kind::Watermark => core::Operation::Watermark(core::Watermark {
                text: self.watermark.clone(),
                font_size: self.watermark_size,
                color: self.watermark_color,
                position: match self.watermark_position {
                    0 => core::WatermarkPosition::TopLeft,
                    1 => core::WatermarkPosition::TopRight,
                    2 => core::WatermarkPosition::Center,
                    3 => core::WatermarkPosition::BottomLeft,
                    _ => core::WatermarkPosition::BottomRight,
                },
                margin: self.watermark_margin,
            }),
            Kind::Metadata | Kind::Dimensions => core::Operation::Inspect,
            Kind::RemoveMetadata => core::Operation::RemoveMetadata,
            Kind::Grayscale => core::Operation::Grayscale,
            Kind::Invert => core::Operation::Invert,
            Kind::Threshold => core::Operation::Threshold {
                cutoff: self.threshold_cutoff,
            },
            Kind::Posterize => core::Operation::Posterize {
                levels: self.posterize_levels,
            },
            Kind::Solarize => core::Operation::Solarize {
                cutoff: self.solarize_cutoff,
            },
            Kind::Blur => core::Operation::Blur {
                radius: self.blur_radius,
            },
            Kind::EdgeDetection => core::Operation::EdgeDetection,
            Kind::Emboss => core::Operation::Emboss,
            Kind::Pixelate => core::Operation::Pixelate {
                block_size: self.pixel_block_size,
            },
            Kind::Sharpen => core::Operation::Sharpen,
            Kind::Sepia => core::Operation::Sepia,
            Kind::Duotone => core::Operation::Duotone {
                shadows: self.shadow_color,
                highlights: self.highlight_color,
            },
            Kind::Colorize => core::Operation::Colorize {
                color: self.tint_color,
            },
            Kind::Gamma => core::Operation::Gamma {
                hundredths: self.gamma_hundredths,
            },
            Kind::HueShift => core::Operation::HueShift {
                degrees: self.hue_degrees,
            },
            Kind::Vignette => core::Operation::Vignette {
                size: self.vignette_size,
            },
            Kind::FilmGrain => core::Operation::FilmGrain {
                amount: self.grain_amount,
                seed: self.grain_seed,
            },
            Kind::PencilSketch => core::Operation::PencilSketch {
                line_strength: self.sketch_strength,
            },
            Kind::Halftone => core::Operation::Halftone {
                dot_size: self.halftone_size,
            },
        };
        options
    }
    fn preview(&mut self, ctx: &egui::Context) {
        let Some(preset) = self.selected.map(|i| &PRESETS[i]) else {
            return;
        };
        let Some(entry) = self.queue.get(self.active) else {
            return;
        };
        let path = entry.path.clone();
        let options = self.prepared();
        let source = preset.source;
        self.notice = None;
        self.spawn(ctx, move |tx, cancel| {
            let result = (|| {
                match core::process_file_preview_pair(&path, &options, &cancel) {
                    Ok((before, mut processed)) => {
                        validate_source(source, &processed.metadata)?;
                        tx.send(Event::Original {
                            preview: before,
                            metadata: processed.metadata.clone(),
                        })
                        .map_err(|_| "Image task closed.".to_owned())?;
                        processed.output = None;
                        Ok(Event::Preview { processed })
                    }
                    Err(error) => {
                        // An invalid crop still needs an original canvas to adjust. This
                        // independent inspection is never paired with a transformed result.
                        let mut inspection = options.clone();
                        inspection.operation = core::Operation::Inspect;
                        inspection.convert_resize = None;
                        inspection.flip = None;
                        if let Ok(original) = core::process_file(&path, &inspection, &cancel) {
                            if validate_source(source, &original.metadata).is_ok() {
                                let _ = tx.send(Event::Original {
                                    preview: original.preview,
                                    metadata: original.metadata,
                                });
                            }
                        }
                        Err(error)
                    }
                }
            })();
            let event = result.unwrap_or_else(|error| Event::Failed { index: None, error });
            let _ = tx.send(event);
        });
    }
    fn add_files(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new()
                .set_parent(frame)
                .set_title("Choose images")
                .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp", "avif"]);
            self.spawn(ctx, move |tx, cancel| {
                if let Some(files) = pollster::block_on(dialog.pick_files()) {
                    if !cancel.load(Ordering::Relaxed) {
                        let _ = tx.send(Event::Picked(
                            files.into_iter().map(|f| f.path().to_path_buf()).collect(),
                        ));
                    }
                }
            });
        }
        #[cfg(target_os = "android")]
        {
            let _ = (frame, ctx);
            self.notice=Some("Image tools file access is available on desktop. Android document-provider support is not implemented yet.".into());
        }
    }
    fn export(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        let Some(index) = self.selected else {
            return;
        };
        let preset = &PRESETS[index];
        if self.queue.is_empty() || (!preset.batch && self.queue.len() != 1) {
            self.notice =
                Some("This task needs one image. Use a Batch task for multiple files.".into());
            return;
        }
        let paths: Vec<_> = self.queue.iter().map(|e| e.path.clone()).collect();
        let options = self.prepared();
        let report = matches!(preset.kind, Kind::Metadata | Kind::Dimensions);
        let archive = self.archive && paths.len() > 1;
        let ext = if archive {
            "zip"
        } else if report {
            "json"
        } else {
            options.format.extension()
        };
        #[cfg(not(target_os = "android"))]
        {
            let dialog = rfd::AsyncFileDialog::new().set_parent(frame).set_title(
                if paths.len() > 1 && !archive {
                    "Choose a folder for image copies"
                } else {
                    "Save image copy"
                },
            );
            let name = format!("{}-{}.{}", safe_stem(&paths[0]), preset.id, ext);
            let dialog = dialog.set_file_name(name);
            let source = preset.source;
            let id = preset.id;
            let batch = paths.len() > 1;
            let kind = preset.kind;
            self.notice = None;
            self.spawn(ctx, move |tx, cancel| {
                let destination = if batch && !archive {
                    pollster::block_on(dialog.pick_folder())
                } else {
                    pollster::block_on(dialog.add_filter("Result", &[ext]).save_file())
                };
                let Some(destination) = destination else {
                    return;
                };
                let destination = destination.path().to_path_buf();
                export_worker::run(
                    &tx,
                    &cancel,
                    &paths,
                    &options,
                    &destination,
                    source,
                    id,
                    kind,
                    batch,
                    archive,
                );
            });
        }
        #[cfg(target_os = "android")]
        {
            let _ = (frame, ctx, paths, options, ext);
            self.notice = Some(
                "Image tools export is not implemented for the Android document provider.".into(),
            );
        }
    }

    pub fn pick_files(&mut self, frame: &eframe::Frame, ctx: &egui::Context) -> Result<(), String> {
        if self.is_busy() {
            return Err("Wait for the current image task first.".into());
        }
        self.add_files(frame, ctx);
        Ok(())
    }
    pub fn start_export(
        &mut self,
        destination: PathBuf,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        if self.is_busy() {
            return Err("Wait for the current image task first.".into());
        }
        let preset = self
            .selected
            .map(|i| &PRESETS[i])
            .ok_or("Choose an image tool first.")?;
        if self.queue.is_empty() || (!preset.batch && self.queue.len() != 1) {
            return Err("Choose the required number of images first.".into());
        }
        let paths: Vec<_> = self.queue.iter().map(|e| e.path.clone()).collect();
        let batch = paths.len() > 1;
        let options = self.prepared();
        let source = preset.source;
        let id = preset.id;
        let kind = preset.kind;
        self.notice = None;
        let archive = self.archive && batch;
        self.spawn(ctx, move |tx, cancel| {
            export_worker::run(
                &tx,
                &cancel,
                &paths,
                &options,
                &destination,
                source,
                id,
                kind,
                batch,
                archive,
            )
        });
        Ok(())
    }

    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool, mobile: bool) {
        ui.painter()
            .rect_filled(ui.max_rect(), 0, ui_kit::chrome(dark).canvas);
        egui::Frame::new()
            .fill(ui_kit::chrome(dark).canvas)
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| self.show_content(ui, frame, dark, mobile));
    }

    fn show_content(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool, mobile: bool) {
        self.tick(ui.ctx());
        let colors = ui_kit::chrome(dark);
        let compact = mobile || ui.available_width() < 680.0;
        ui.spacing_mut().interact_size.y = if compact { 44.0 } else { 34.0 };
        #[cfg(target_os = "android")]
        {
            ui.heading("Image tools");
            ui.label("This local file workflow is currently available on desktop. Android document-provider access is not implemented yet.");
            return;
        }
        let Some(index) = self.selected else {
            self.library_ui(ui, dark);
            return;
        };
        let preset = &PRESETS[index];
        egui::Panel::bottom("image-tools-actions")
            .resizable(false)
            .show_inside(ui, |ui| {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let valid = !self.queue.is_empty() && (preset.batch || self.queue.len() == 1);
                    if ui
                        .add_enabled(
                            !self.is_busy() && valid,
                            egui::Button::new(
                                if matches!(preset.kind, Kind::Metadata | Kind::Dimensions) {
                                    "Inspect image"
                                } else {
                                    "Preview changes"
                                },
                            ),
                        )
                        .clicked()
                    {
                        self.preview(ui.ctx());
                    }
                    let export = if self.queue.len() > 1 {
                        "Export copies…"
                    } else if matches!(preset.kind, Kind::Metadata | Kind::Dimensions) {
                        "Save report…"
                    } else {
                        "Save a copy…"
                    };
                    if ui
                        .add_enabled(
                            !self.is_busy() && valid,
                            egui::Button::new(RichText::new(export).color(if dark {
                                egui::Color32::from_gray(22)
                            } else {
                                egui::Color32::WHITE
                            }))
                            .fill(crate::Workspace::Images.accent(dark))
                            .stroke(egui::Stroke::NONE),
                        )
                        .clicked()
                    {
                        self.export(frame, ui.ctx());
                    }
                    if self.is_busy() {
                        ui.spinner();
                        if ui.button("Cancel task").clicked() {
                            self.cancel();
                        }
                    }
                });
                ui.label(
                    RichText::new(if compact {
                        "New copies · originals kept"
                    } else {
                        "Originals stay unchanged. Existing destination files are never replaced."
                    })
                    .size(11.0)
                    .color(colors.muted),
                );
                ui.add_space(6.0);
            });
        egui::ScrollArea::vertical().id_salt("image-tools-body").auto_shrink([false,false]).show(ui,|ui|{
            if compact {
                if ui.add_enabled(!self.is_busy(),egui::Button::new("All image tools")).clicked(){let _=self.browse();}
                ui.add_space(6.0);
                ui.label(RichText::new(preset.name).size(24.0).strong());
            } else {
                ui.horizontal_wrapped(|ui|{
                    if ui.add_enabled(!self.is_busy(),egui::Button::new("All image tools")).clicked(){let _=self.browse();}
                    ui.label(RichText::new(preset.name).size(24.0).strong());
                });
            }
            ui.label(RichText::new(preset.description).color(colors.muted));
            ui.add_space(12.0);
            if let Some(notice)=&self.notice{ui.colored_label(ui.visuals().error_fg_color,notice);ui.add_space(8.0);}
            egui::Frame::new().fill(colors.surface).stroke(egui::Stroke::new(1.0,colors.line)).corner_radius(10).inner_margin(14).show(ui,|ui|{
                ui.horizontal_wrapped(|ui|{
                    ui.label(RichText::new(format!("{} image{}",self.queue.len(),if self.queue.len()==1{""}else{"s"})).strong());
                    if ui.add_enabled(!self.is_busy(),egui::Button::new("Add images…")).clicked(){self.add_files(frame,ui.ctx());}
                    if self.queue.len()>1 && ui.add_enabled(!self.is_busy(),egui::Button::new("Clear queue")).clicked(){let _=self.clear_queue();}
                });
                if self.queue.is_empty(){ui.label("Choose PNG, JPEG, WebP, BMP or AVIF files to begin.");}
                if !preset.batch&&self.queue.len()>1{ui.colored_label(ui.visuals().error_fg_color,"This task works on one image. Remove extra files or choose a Batch task.");}
                let mut select=None;let mut remove=None;let mut movement=None;
                egui::ScrollArea::vertical().id_salt("image-tools-queue").max_height(180.0).show(ui,|ui|{
                    for (i,entry) in self.queue.iter().enumerate(){
                        ui.push_id(i,|ui|{
                            ui.add_enabled_ui(!self.is_busy(),|ui|{
                                ui.horizontal(|ui| {
                                    let name=file_name(&entry.path);
                                    let available=(ui.available_width()-78.0).max(24.0);
                                    if ui.add_sized([available,ui.spacing().interact_size.y],egui::Button::new(RichText::new(&name)).selected(self.active==i).truncate()).on_hover_text(entry.path.display().to_string()).clicked(){select=Some(i);}
                                    if ui.button("Remove").clicked(){remove=Some(i);}
                                });
                                if self.queue.len()>1 {ui.horizontal(|ui|{
                                    if ui.add_enabled(i>0,egui::Button::new("Move up")).clicked(){movement=Some((i,i-1));}
                                    if ui.add_enabled(i+1<self.queue.len(),egui::Button::new("Move down")).clicked(){movement=Some((i,i+1));}
                                });}
                            });
                            ui.label(RichText::new(&entry.status).size(12.0).color(colors.muted));
                            if let Some(path)=&entry.output{ui.label(RichText::new(format!("Saved: {}",path.display())).size(11.0).color(colors.muted));}
                            if !entry.warnings.is_empty(){ui.collapsing(format!("Output notes ({})",entry.warnings.len()),|ui|{for warning in &entry.warnings{ui.label(warning);}});}
                            ui.separator();
                        });
                    }
                });
                if let Some(i)=select{self.active=i;self.preview=None;}
                if let Some(i)=remove{self.queue.remove(i);self.active=self.active.min(self.queue.len().saturating_sub(1));self.preview=None;self.dirty=!self.queue.is_empty();}
                if let Some((a,b))=movement{self.queue.swap(a,b);if self.active==a{self.active=b;}else if self.active==b{self.active=a;}self.dirty=true;}
            });
            ui.add_space(12.0);
            if self.queue.len()>1 {ui.add_enabled_ui(!self.is_busy(),|ui|{ui.checkbox(&mut self.archive,"Export one ZIP archive");});}
            let before=self.option_key();
            let inspect_only=matches!(preset.kind,Kind::Metadata|Kind::Dimensions);
            if !compact && ui.available_width()>=840.0 {
                ui.columns(2,|columns|{
                    columns[0].with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        ui.set_min_width(ui.available_width());
                        if inspect_only {self.information_ui(ui,preset,dark);}
                        else {ui.add_enabled_ui(!self.is_busy(),|ui|self.options_ui(ui,preset,dark));}
                    });
                    if before!=self.option_key(){self.invalidate();}
                    columns[1].with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        ui.set_min_width(ui.available_width());
                        self.preview_ui(ui,preset,dark);
                    });
                });
            }else{
                if !inspect_only {ui.add_enabled_ui(!self.is_busy(),|ui|self.options_ui(ui,preset,dark));}
                if before!=self.option_key(){self.invalidate();}
                ui.add_space(12.0);self.preview_ui(ui,preset,dark);
                if inspect_only {self.information_ui(ui,preset,dark);}
            }
            ui.add_space(16.0);
        });
    }

    fn preview_ui(&mut self, ui: &mut egui::Ui, preset: &Preset, dark: bool) {
        let colors = ui_kit::chrome(dark);
        let busy = self.is_busy();
        let mut crop = None;
        if let Some(preview) = &self.preview {
            let crop_mode = preset.kind == Kind::Crop && !preset.batch;
            if preview.after.is_some() {
                ui.horizontal_wrapped(|ui| {
                    for (view, label) in [
                        (PreviewView::Original, "Original"),
                        (PreviewView::Result, "Result"),
                        (PreviewView::Compare, "Compare"),
                    ] {
                        if ui
                            .add(egui::Button::new(label).selected(self.preview_view == view))
                            .clicked()
                        {
                            self.preview_view = view;
                        }
                    }
                });
                ui.add_space(8.0);
            }
            // Keep dimensions with the view selector, before the tall preview.
            // Long help text and metadata use natural left alignment in columns.
            let dimensions = if preview.after.is_some() && self.preview_view == PreviewView::Result
            {
                format!("Result · {} × {} pixels", preview.width, preview.height)
            } else if preview.after.is_some() && self.preview_view == PreviewView::Compare {
                format!(
                    "{} · {} × {} → {} × {} pixels",
                    preview.metadata.format,
                    preview.metadata.oriented_width,
                    preview.metadata.oriented_height,
                    preview.width,
                    preview.height
                )
            } else {
                format!(
                    "{} · {} × {} pixels",
                    preview.metadata.format,
                    preview.metadata.oriented_width,
                    preview.metadata.oriented_height
                )
            };
            ui.label(RichText::new(dimensions).size(12.0).color(colors.muted));
            if crop_mode && self.preview_view != PreviewView::Result {
                let bounds = preview_image(ui, "Original preview", &preview.before, dark);
                if !busy {
                    crop = crop_handles(
                        ui,
                        bounds,
                        [
                            preview.metadata.oriented_width,
                            preview.metadata.oriented_height,
                        ],
                        [self.x, self.y, self.width, self.height],
                        self.crop_ratio,
                    );
                }
                ui.label(
                    RichText::new("Drag a corner to crop, or use the pixel fields.")
                        .size(12.0)
                        .color(colors.muted),
                );
                if self.preview_view != PreviewView::Original {
                    if let Some(after) = &preview.after {
                        preview_image(ui, "Result preview", after, dark);
                    }
                }
            } else if let Some(after) = &preview.after {
                match self.preview_view {
                    PreviewView::Original => {
                        preview_image(ui, "Original preview", &preview.before, dark);
                    }
                    PreviewView::Result => {
                        preview_image(ui, "Result preview", after, dark);
                    }
                    PreviewView::Compare => {
                        if ui.available_width() >= 600.0 {
                            ui.columns(2, |columns| {
                                preview_image(
                                    &mut columns[0],
                                    "Original preview",
                                    &preview.before,
                                    dark,
                                );
                                preview_image(&mut columns[1], "Result preview", after, dark);
                            });
                        } else {
                            preview_image(ui, "Original preview", &preview.before, dark);
                            preview_image(ui, "Result preview", after, dark);
                        }
                    }
                }
            } else {
                preview_image(ui, "Original preview", &preview.before, dark);
            }
            if !preview.warnings.is_empty() {
                ui.collapsing("Processing notes", |ui| {
                    for warning in &preview.warnings {
                        ui.label(RichText::new(warning).color(colors.muted));
                    }
                });
            }
        } else {
            egui::Frame::new().fill(colors.surface).stroke(egui::Stroke::new(1.0,colors.line)).corner_radius(10).inner_margin(20).show(ui,|ui|{
                ui.set_min_height(180.0);ui.label(RichText::new("Image preview").size(18.0).strong());
                ui.label("Choose an image, then Preview changes to compare a fitted original and result.");
            });
        }
        if let Some([x, y, width, height]) = crop {
            self.x = x;
            self.y = y;
            self.width = width;
            self.height = height;
            self.invalidate();
        }
    }

    fn information_ui(&self, ui: &mut egui::Ui, preset: &Preset, dark: bool) {
        ui.label(RichText::new("Image information").strong());
        if let Some(preview) = &self.preview {
            metadata_rows(
                ui,
                &metadata_json(&preview.metadata, preset.kind == Kind::Dimensions),
                dark,
            );
        } else {
            ui.label(
                "Choose an image, then Inspect image to read its dimensions and recorded metadata.",
            );
        }
    }

    fn options_ui(&mut self, ui: &mut egui::Ui, preset: &Preset, dark: bool) {
        let colors = ui_kit::chrome(dark);
        egui::Frame::new().fill(colors.surface).stroke(egui::Stroke::new(1.0,colors.line)).corner_radius(10).inner_margin(14).show(ui,|ui|{
            ui.label(RichText::new("Options").strong());ui.add_space(6.0);
            match preset.kind {
                Kind::Resize=>{
                    ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut self.percent_mode,false,"Pixels");ui.selectable_value(&mut self.percent_mode,true,"Percent");});
                    if self.percent_mode {let label=ui.label("Scale (%)");ui.add(egui::DragValue::new(&mut self.percent).range(0.1..=1000.0).speed(1.0)).labelled_by(label.id);}
                    else {
                    ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut self.fit,true,"Fit within bounds");ui.selectable_value(&mut self.fit,false,"Exact dimensions");});
                    number(ui,"Width (px)",&mut self.width,1..=16000);number(ui,"Height (px)",&mut self.height,1..=16000);
                    ui.label(if self.fit{"Keeps the aspect ratio within these bounds."}else{"Exact dimensions may stretch the image."});
                    }
                }
                Kind::Crop if preset.batch=>{
                    number(ui,"Ratio width",&mut self.ratio_width,1..=10000);number(ui,"Ratio height",&mut self.ratio_height,1..=10000);
                    ui.label("Centered crop calculated separately for each image after orientation.");
                }
                Kind::Crop=>{
                    choice(ui,"Aspect ratio",&mut self.crop_ratio,&["Free","1 : 1","4 : 3","3 : 2","16 : 9"]);
                    number(ui,"Left (px)",&mut self.x,0..=16000);number(ui,"Top (px)",&mut self.y,0..=16000);
                    number(ui,"Width (px)",&mut self.width,1..=16000);
                    if let Some((a,b))=crop_ratio(self.crop_ratio){self.height=((self.width as u64*b as u64/a as u64).max(1).min(16000)) as u32;ui.label(format!("Height: {} px",self.height));}else{number(ui,"Height (px)",&mut self.height,1..=16000);}
                    ui.label("Coordinates refer to orientation-adjusted pixels. Out-of-bounds crops are rejected.");
                }
                Kind::Rotate=>{
                    ui.checkbox(&mut self.straighten,"Straighten by angle");
                    if self.straighten {let label=ui.label("Clockwise angle (degrees)");ui.add(egui::DragValue::new(&mut self.degrees).range(-180.0..=180.0).speed(0.1)).labelled_by(label.id);}
                    else {choice(ui,"Rotation",&mut self.rotation,&["90° clockwise","180°","270° clockwise"]);}
                    choice(ui,"Flip after rotation",&mut self.rotate_flip,&["None","Horizontal","Vertical"]);
                }
                Kind::Flip=>{ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut self.vertical,false,"Horizontal");ui.selectable_value(&mut self.vertical,true,"Vertical");});}
                Kind::Watermark=>{
                    let label=ui.label("Watermark text");ui.add(egui::TextEdit::singleline(&mut self.watermark).char_limit(200).desired_width(f32::INFINITY)).labelled_by(label.id);
                    number(ui,"Text size (px)",&mut self.watermark_size,8..=256);
                    number(ui,"Margin (px)",&mut self.watermark_margin,0..=1000);
                    choice(ui,"Position",&mut self.watermark_position,&["Top left","Top right","Center","Bottom left","Bottom right"]);
                    ui.horizontal_wrapped(|ui|{ui.label("Text color and opacity");ui.color_edit_button_srgba_unmultiplied(&mut self.watermark_color);});
                    ui.label("Uses bundled Manrope. Printable ASCII text only; unsupported characters are rejected.");
                }
                Kind::Grayscale=>{}
                Kind::Invert=>{}
                Kind::Threshold=>{
                    let label=ui.label("Brightness cutoff (0–255)");
                    ui.add(egui::Slider::new(&mut self.threshold_cutoff,0..=255)).labelled_by(label.id);
                }
                Kind::Posterize=>{
                    let label=ui.label("Levels per channel (2–256)");
                    ui.add(egui::Slider::new(&mut self.posterize_levels,2..=256)).labelled_by(label.id);
                }
                Kind::Solarize=>{
                    let label=ui.label("Channel cutoff (0–255)");
                    ui.add(egui::Slider::new(&mut self.solarize_cutoff,0..=255)).labelled_by(label.id);
                }
                Kind::Blur=>{
                    let label=ui.label("Gaussian radius (px)");
                    ui.add(egui::Slider::new(&mut self.blur_radius,1..=40)).labelled_by(label.id);
                }
                Kind::EdgeDetection=>{}
                Kind::Emboss=>{}
                Kind::Pixelate=>{
                    let label=ui.label("Block size (px)");
                    ui.add(egui::Slider::new(&mut self.pixel_block_size,2..=80)).labelled_by(label.id);
                }
                Kind::Sharpen=>{}
                Kind::Sepia=>{}
                Kind::Duotone=>{
                    color_option(ui,"Shadow color","Shadow color (hex)",&mut self.shadow_color,&mut self.shadow_hex);
                    color_option(ui,"Highlight color","Highlight color (hex)",&mut self.highlight_color,&mut self.highlight_hex);
                }
                Kind::Colorize=>{color_option(ui,"Tint color","Tint color (hex)",&mut self.tint_color,&mut self.tint_hex);}
                Kind::Gamma=>{
                    let label=ui.label("Gamma");
                    let mut gamma=f64::from(self.gamma_hundredths)/100.0;
                    if ui.add(egui::Slider::new(&mut gamma,0.20..=3.00).step_by(0.01).fixed_decimals(2)).labelled_by(label.id).changed() {
                        self.gamma_hundredths=(gamma*100.0).round() as u16;
                    }
                }
                Kind::HueShift=>{
                    let label=ui.label("Hue shift (degrees)");
                    ui.add(egui::Slider::new(&mut self.hue_degrees,-180..=180)).labelled_by(label.id);
                }
                Kind::Vignette=>{
                    let label=ui.label("Vignette size (%)");
                    ui.add(egui::Slider::new(&mut self.vignette_size,10..=100)).labelled_by(label.id);
                }
                Kind::FilmGrain=>{
                    let label=ui.label("Grain amount (%)");
                    ui.add(egui::Slider::new(&mut self.grain_amount,1..=100)).labelled_by(label.id);
                    number(ui,"Grain seed",&mut self.grain_seed,0..=u32::MAX);
                }
                Kind::PencilSketch=>{
                    let label=ui.label("Line strength");
                    ui.add(egui::Slider::new(&mut self.sketch_strength,1..=10)).labelled_by(label.id);
                }
                Kind::Halftone=>{
                    let label=ui.label("Dot size (px)");
                    ui.add(egui::Slider::new(&mut self.halftone_size,4..=40)).labelled_by(label.id);
                }
                Kind::Metadata=>{ui.label("Shows technical properties and available EXIF / GPS fields. Reports can contain location information.");}
                Kind::Dimensions=>{ui.label("Shows source and orientation-adjusted dimensions without changing the file.");}
                Kind::RemoveMetadata=>{ui.label("Creates a re-encoded copy without EXIF, XMP or ICC blocks. This is not a byte-preserving metadata edit.");}
                Kind::Convert=>{
                    ui.checkbox(&mut self.convert_resize,"Resize while converting");
                    if self.convert_resize {number(ui,"Maximum width (px)",&mut self.width,1..=16000);number(ui,"Maximum height (px)",&mut self.height,1..=16000);ui.checkbox(&mut self.fit,"Keep aspect ratio");}
                }
            }
            if preset.kind.is_effect() {
                ui.add_space(8.0);
                let label=ui.label("Strength (%)");
                ui.add(egui::Slider::new(&mut self.options.effect_strength,0..=100)).labelled_by(label.id);

            }
            if !matches!(preset.kind,Kind::Metadata|Kind::Dimensions) {
                ui.add_space(8.0);
                if let Some(format)=preset.format {ui.label(format!("Output: {}",format.extension().to_uppercase()));}
                else {
                    let label=ui.label("Output format");
                    egui::ComboBox::from_id_salt("image-tools-format").selected_text(self.options.format.extension().to_uppercase()).show_ui(ui,|ui|{
                        ui.selectable_value(&mut self.options.format,core::OutputFormat::Png,"PNG");
                        ui.selectable_value(&mut self.options.format,core::OutputFormat::Jpeg,"JPEG");
                        ui.selectable_value(&mut self.options.format,core::OutputFormat::WebP,"WebP");
                        ui.selectable_value(&mut self.options.format,core::OutputFormat::Avif,"AVIF");
                    }).response.labelled_by(label.id);
                }
                let format=preset.format.unwrap_or(self.options.format);
                if format==core::OutputFormat::WebP {ui.checkbox(&mut self.options.webp_lossless,"Lossless WebP");}
                if matches!(format,core::OutputFormat::Jpeg|core::OutputFormat::Avif)||(format==core::OutputFormat::WebP&&!self.options.webp_lossless) {let label=ui.label("Output quality");ui.add(egui::Slider::new(&mut self.options.jpeg_quality,1..=100)).labelled_by(label.id);}
                if format==core::OutputFormat::Jpeg {
                    ui.horizontal_wrapped(|ui|{ui.label("Transparency background");ui.color_edit_button_srgb(&mut self.options.jpeg_background);});
                }
                ui.add_space(8.0);
                ui.label(RichText::new("New copies · metadata removed").size(12.0).color(colors.muted));
                if preset.kind.is_effect() {
                    ui.collapsing("Effect details",|ui|{
                        ui.label(match preset.kind {
                            Kind::Grayscale=>"Uses weighted RGB brightness: 21.26% red, 71.52% green and 7.22% blue. Transparency is unchanged.",
                            Kind::Invert=>"Replaces every color channel with 255 minus its value. Transparency is unchanged.",
                            Kind::Threshold=>"At 100% strength, brightness at or above the cutoff becomes white; lower values become black. PNG or lossless WebP keeps exact black and white pixels.",
                            Kind::Posterize=>"At 100% strength, each RGB channel uses its nearest evenly spaced level. Fewer levels create flatter colors; 256 keeps original colors.",
                            Kind::Solarize=>"At 100% strength, channels at or above the cutoff are inverted. A cutoff of zero inverts every channel. Transparency is unchanged.",
                            Kind::Blur=>"A larger radius softens more detail. Transparent edges soften with the image.",
                            Kind::EdgeDetection=>"Trace brightness changes with Sobel outlines. Full strength produces light edges on a dark background.",
                            Kind::Emboss=>"Create a raised-relief effect with neutral-gray shading. Lower Strength blends in the original colors.",
                            Kind::Pixelate=>"Each square uses its average color and transparency. Larger blocks make a coarser mosaic.",
                            Kind::Sharpen=>"Increase edge contrast. Lower Strength keeps the change subtle and reduces harsh edges.",
                            Kind::Sepia=>"Warm brown tones from a sepia color transform. Lower Strength blends in the original colors.",
                            Kind::Duotone=>"Map brightness between your shadow and highlight colors. Use a dark shadow and light highlight for natural contrast.",
                            Kind::Colorize=>"Map grayscale brightness from black to the chosen tint. Dark tints darken the result. This does not restore original colors.",
                            Kind::Gamma=>"1.00 is neutral. Higher values brighten midtones; lower values darken them.",
                            Kind::HueShift=>"Rotate hue while retaining saturation and brightness. Zero keeps the original colors.",
                            Kind::Vignette=>"A larger size keeps a wider center clear; 100 leaves the image unchanged. Strength controls how much the edges darken.",
                            Kind::FilmGrain=>"Amount controls monochrome grain. The same seed repeats the same pattern, including in exported copies.",
                            Kind::PencilSketch=>"Higher line strength makes brightness edges darker. This edge sketch does not recreate hand-drawn pencil strokes.",
                            Kind::Halftone=>"Dot size sets the grid spacing. Darker regions receive larger black dots; the image dimensions stay unchanged.",
                            _=>"",
                        });
                        ui.label("0% Strength keeps the original pixels; 100% applies the full effect. Choose Preview changes to refresh the result.");
                    });
                }
                ui.collapsing("Output details",|ui|{ui.label("Copies use 8-bit output with orientation baked into pixels. EXIF, XMP and ICC blocks are not copied. PNG/WebP retain transparency; JPEG uses the chosen background.");});
                ui.label(RichText::new("Limits: 32 MiB per source · 16 megapixels (4 for AVIF) · 64 files per queue.").size(11.0).color(colors.muted));
            }
        });
    }

    fn option_key(&self) -> String {
        format!("{:?}", self.prepared())
    }
    fn invalidate(&mut self) {
        if let Some(preview) = &mut self.preview {
            preview.after = None;
            preview.width = preview.metadata.oriented_width;
            preview.height = preview.metadata.oriented_height;
            preview.warnings.clear();
        }
        self.dirty = !self.queue.is_empty();
        for e in &mut self.queue {
            e.output = None;
            e.status = "Ready · options changed".into();
            e.warnings.clear();
        }
    }
    pub fn select(&mut self, id: &str) -> Result<(), String> {
        if !polymath_local_tools::tool_scope::is_enabled(id) {
            return Err("This image tool was removed from your tool selection.".into());
        }
        if self.is_busy() {
            return Err("Wait for the current image task or cancel it first.".into());
        }
        let index = PRESETS
            .iter()
            .position(|p| p.id == id)
            .ok_or("Unknown image tool.")?;
        if self.selected != Some(index) {
            self.selected = Some(index);
            self.invalidate();
            self.notice = None;
        }
        Ok(())
    }
    pub fn add_paths(&mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        if self.is_busy() {
            return Err("Wait for the current image task first.".into());
        }
        if self.queue.len() + paths.len() > core::MAX_BATCH_INPUTS {
            return Err("Choose at most 64 images in total.".into());
        }
        for path in paths {
            if !self.queue.iter().any(|e| e.path == path) {
                self.queue.push(Entry {
                    path,
                    status: "Ready".into(),
                    output: None,
                    warnings: Vec::new(),
                });
            }
        }
        self.dirty = !self.queue.is_empty();
        Ok(())
    }
    pub fn start_preview(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.is_busy() {
            return Err("Wait for the current image task first.".into());
        }
        if self.selected.is_none() || self.queue.get(self.active).is_none() {
            return Err("Choose a tool and image first.".into());
        }
        self.preview(ctx);
        Ok(())
    }
    pub fn clear_queue(&mut self) -> Result<(), String> {
        if self.is_busy() {
            return Err("Wait for the current image task first.".into());
        }
        self.queue.clear();
        self.preview = None;
        self.dirty = false;
        self.active = 0;
        self.notice = None;
        Ok(())
    }
    pub fn browse(&mut self) -> Result<(), String> {
        if self.is_busy() {
            return Err("Wait for the current image task first.".into());
        }
        self.selected = None;
        Ok(())
    }
    pub fn cancel(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
            self.notice = Some("Cancellation requested. Already saved copies are kept.".into());
        }
    }
}

fn enabled_presets() -> impl Iterator<Item = &'static Preset> {
    PRESETS
        .iter()
        .filter(|preset| polymath_local_tools::tool_scope::is_enabled(preset.id))
}

pub(crate) fn tools() -> Vec<serde_json::Value> {
    enabled_presets()
        .map(|p| serde_json::json!({"id":p.id,"name":p.name,"group":p.group,"batch":p.batch}))
        .collect()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
fn safe_stem(path: &Path) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let name: String = stem
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '/' | '\\'))
        .scan(0usize, |bytes, c| {
            *bytes += c.len_utf8();
            if *bytes <= 160 { Some(c) } else { None }
        })
        .collect();
    if name.is_empty() {
        "image".into()
    } else {
        name
    }
}
fn available_name(folder: &Path, source: &Path, id: &str, ext: &str) -> Result<PathBuf, String> {
    let stem = safe_stem(source);
    for n in 0..1000 {
        let name = if n == 0 {
            format!("{stem}-{id}.{ext}")
        } else {
            format!("{stem}-{id}-{n}.{ext}")
        };
        let path = folder.join(name);
        if !path.try_exists().map_err(|e| e.to_string())? {
            return Ok(path);
        }
    }
    Err("Could not choose an unused output name after 1,000 candidates.".into())
}
fn validate_source(expected: Option<&str>, metadata: &core::Metadata) -> Result<(), String> {
    if let Some(expected) = expected {
        if metadata.format != expected {
            return Err(format!(
                "This preset accepts {expected}; the selected image is {}.",
                metadata.format
            ));
        }
    }
    Ok(())
}
fn texture(ctx: &egui::Context, name: &str, preview: core::Preview) -> egui::TextureHandle {
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [preview.width as usize, preview.height as usize],
        &preview.rgba,
    );
    ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
}
fn preview_image(
    ui: &mut egui::Ui,
    label: &str,
    texture: &egui::TextureHandle,
    dark: bool,
) -> egui::Rect {
    ui.label(RichText::new(label).strong());
    let width = ui.available_width().max(1.0);
    let height = (ui.ctx().content_rect().height() * 0.36).clamp(160.0, 320.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let colors = ui_kit::chrome(dark);
    ui.painter().rect_filled(rect, 8, colors.surface);
    let size = texture.size_vec2();
    let fitted = size * ((width - 16.0).max(1.0) / size.x).min((height - 16.0).max(1.0) / size.y);
    let bounds = egui::Rect::from_center_size(rect.center(), fitted);
    let cell = 12.0;
    let rows = (fitted.y / cell).ceil() as usize;
    let cols = (fitted.x / cell).ceil() as usize;
    for y in 0..rows {
        for x in 0..cols {
            let tile = egui::Rect::from_min_size(
                bounds.min + vec2(x as f32 * cell, y as f32 * cell),
                vec2(cell, cell),
            )
            .intersect(bounds);
            ui.painter().rect_filled(
                tile,
                0,
                egui::Color32::from_gray(if (x + y) % 2 == 0 { 180 } else { 220 }),
            );
        }
    }
    ui.painter().image(
        texture.id(),
        bounds,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
    ui.painter().rect_stroke(
        rect,
        8,
        egui::Stroke::new(1.0, colors.line),
        egui::StrokeKind::Inside,
    );
    bounds
}

fn color_hex(color: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
}

fn parse_color_hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    if digits.len() != 6 || !digits.bytes().all(|value| value.is_ascii_hexdigit()) {
        return None;
    }
    Some([
        u8::from_str_radix(&digits[0..2], 16).ok()?,
        u8::from_str_radix(&digits[2..4], 16).ok()?,
        u8::from_str_radix(&digits[4..6], 16).ok()?,
    ])
}

fn color_option(
    ui: &mut egui::Ui,
    name: &str,
    hex_label: &str,
    color: &mut [u8; 3],
    draft: &mut String,
) {
    let label = ui.label(hex_label);
    ui.horizontal_wrapped(|ui| {
        let (rect, swatch) = ui.allocate_exact_size(
            egui::vec2(
                38.0_f32.max(ui.spacing().interact_size.y),
                ui.spacing().interact_size.y,
            ),
            egui::Sense::click(),
        );
        swatch.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ColorWell, ui.is_enabled(), hex_label)
        });
        let swatch = swatch
            .labelled_by(label.id)
            .on_hover_text(format!("Choose {}", name.to_lowercase()));
        let visuals = ui.style().interact(&swatch);
        ui.painter().rect_filled(
            rect,
            6,
            egui::Color32::from_rgb(color[0], color[1], color[2]),
        );
        ui.painter()
            .rect_stroke(rect, 6, visuals.fg_stroke, egui::StrokeKind::Inside);
        let geometry_id = egui::Id::unique(("image-effect-color-popup", name));
        ui.ctx().data_mut(|data| {
            data.remove::<egui::Rect>(geometry_id);
        });
        let bounds = ui.ctx().content_rect();
        let picker_width = (bounds.width() - 48.0).clamp(140.0, 220.0);
        let dark = ui.visuals().dark_mode;
        let popup = egui::Popup::menu(&swatch)
            .id(ui.make_persistent_id(("image-effect-color-menu", name)))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .width(picker_width)
            .frame(ui_kit::modal_frame(dark).inner_margin(egui::Margin::same(10)))
            .show(|ui| {
                ui.set_width(picker_width);
                ui.spacing_mut().slider_width = picker_width;
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("Choose {}", name.to_lowercase())).strong());
                    if ui.button("Done").clicked() {
                        ui.close();
                    }
                });
                ui.add_space(6.0);
                let mut chosen = egui::Color32::from_rgb(color[0], color[1], color[2]);
                if egui::color_picker::color_picker_color32(
                    ui,
                    &mut chosen,
                    egui::color_picker::Alpha::Opaque,
                ) {
                    *color = [chosen.r(), chosen.g(), chosen.b()];
                    *draft = color_hex(*color);
                }
            });
        if let Some(popup) = popup {
            ui.ctx()
                .data_mut(|data| data.insert_temp(geometry_id, popup.response.rect));
        }
        let response = ui
            .add(
                egui::TextEdit::singleline(draft)
                    .id_salt(("image-effect-hex", name))
                    .desired_width(100.0)
                    .frame(
                        egui::Frame::new()
                            .fill(ui_kit::chrome(dark).canvas)
                            .stroke(egui::Stroke::new(1.0, ui_kit::chrome(dark).line))
                            .corner_radius(6)
                            .inner_margin(egui::Margin::symmetric(8, 6)),
                    )
                    .char_limit(7)
                    .hint_text("#RRGGBB"),
            )
            .labelled_by(label.id);
        if response.changed() {
            if let Some(value) = parse_color_hex(draft) {
                *color = value;
            }
        }
    });
    if parse_color_hex(draft).is_none() {
        ui.colored_label(
            ui.visuals().error_fg_color,
            "Use six hex digits, such as #28758A.",
        );
    }
}

fn number(ui: &mut egui::Ui, label: &str, value: &mut u32, range: std::ops::RangeInclusive<u32>) {
    let label = ui.label(label);
    ui.add(egui::DragValue::new(value).range(range).speed(1.0))
        .labelled_by(label.id);
}
fn choice(ui: &mut egui::Ui, label: &str, value: &mut usize, choices: &[&str]) {
    let response = ui.label(label);
    egui::ComboBox::from_id_salt(label)
        .selected_text(choices[*value])
        .show_ui(ui, |ui| {
            for (index, text) in choices.iter().enumerate() {
                ui.selectable_value(value, index, *text);
            }
        })
        .response
        .labelled_by(response.id);
}
fn metadata_json(metadata: &core::Metadata, dimensions_only: bool) -> serde_json::Value {
    let mut value = serde_json::json!({"format":metadata.format,"source_width":metadata.source_width,"source_height":metadata.source_height,
        "oriented_width":metadata.oriented_width,"oriented_height":metadata.oriented_height,"orientation":metadata.orientation,"aspect_ratio":metadata.aspect_ratio,"megapixels":metadata.megapixels});
    if !dimensions_only {
        if let Some(object) = value.as_object_mut() {
            object.insert("file_bytes".into(), metadata.file_bytes.into());
            object.insert("bit_depth".into(), metadata.bit_depth.into());
            object.insert("has_alpha".into(), metadata.has_alpha.into());
            object.insert("exif_bytes".into(), metadata.exif_bytes.into());
            object.insert("xmp_bytes".into(), metadata.xmp_bytes.into());
            object.insert("icc_bytes".into(), metadata.icc_bytes.into());
            object.insert("details".into(), metadata.details.clone());
        }
    }
    value
}

fn crop_ratio(index: usize) -> Option<(u32, u32)> {
    match index {
        1 => Some((1, 1)),
        2 => Some((4, 3)),
        3 => Some((3, 2)),
        4 => Some((16, 9)),
        _ => None,
    }
}
fn crop_handles(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    source: [u32; 2],
    crop: [u32; 4],
    ratio: usize,
) -> Option<[u32; 4]> {
    let [sw, sh] = source;
    if sw == 0 || sh == 0 {
        return None;
    }
    let sx = bounds.width() / sw as f32;
    let sy = bounds.height() / sh as f32;
    let left = crop[0].min(sw - 1);
    let top = crop[1].min(sh - 1);
    let right = crop[0].saturating_add(crop[2]).clamp(left + 1, sw);
    let bottom = crop[1].saturating_add(crop[3]).clamp(top + 1, sh);
    let rect = egui::Rect::from_min_max(
        bounds.min + vec2(left as f32 * sx, top as f32 * sy),
        bounds.min + vec2(right as f32 * sx, bottom as f32 * sy),
    );
    ui.painter().rect_stroke(
        rect,
        0,
        egui::Stroke::new(2.0, egui::Color32::WHITE),
        egui::StrokeKind::Inside,
    );
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.left_bottom(),
        rect.right_bottom(),
    ];
    let mut changed = None;
    for (index, point) in corners.into_iter().enumerate() {
        let hit = egui::Rect::from_center_size(point, vec2(20.0, 20.0));
        let id = ui.id().with(("crop-corner", index));
        let response = ui.interact(hit, id, egui::Sense::drag());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                ui.is_enabled(),
                [
                    "Crop top left",
                    "Crop top right",
                    "Crop bottom left",
                    "Crop bottom right",
                ][index],
            )
        });
        ui.painter().rect_filled(
            egui::Rect::from_center_size(point, vec2(8.0, 8.0)),
            2,
            egui::Color32::WHITE,
        );
        if response.has_focus() {
            ui.painter().rect_stroke(
                hit,
                2,
                egui::Stroke::new(2.0, crate::Workspace::Images.accent(ui.visuals().dark_mode)),
                egui::StrokeKind::Inside,
            );
        }
        if response.drag_started() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(id.with("start"), [left, top, right, bottom]));
        }
        if response.dragged() {
            let start = ui
                .ctx()
                .data(|d| d.get_temp::<[u32; 4]>(id.with("start")))
                .unwrap_or([left, top, right, bottom]);
            let delta = response.drag_delta();
            let dx = (delta.x / sx).round() as i64;
            let dy = (delta.y / sy).round() as i64;
            let mut l = start[0];
            let mut t = start[1];
            let mut r = start[2];
            let mut b = start[3];
            if index % 2 == 0 {
                l = (start[0] as i64 + dx).clamp(0, r.saturating_sub(1) as i64) as u32;
            } else {
                r = (start[2] as i64 + dx).clamp(l as i64 + 1, sw as i64) as u32;
            }
            if index < 2 {
                t = (start[1] as i64 + dy).clamp(0, b.saturating_sub(1) as i64) as u32;
            } else {
                b = (start[3] as i64 + dy).clamp(t as i64 + 1, sh as i64) as u32;
            }
            if let Some((a, c)) = crop_ratio(ratio) {
                let h = ((r - l) as u64 * c as u64 / a as u64).max(1).min(sh as u64) as u32;
                if index < 2 {
                    t = b.saturating_sub(h);
                } else {
                    b = t.saturating_add(h).min(sh);
                }
                let w = ((b - t) as u64 * a as u64 / c as u64).max(1).min(sw as u64) as u32;
                if index % 2 == 0 {
                    l = r.saturating_sub(w);
                } else {
                    r = l.saturating_add(w).min(sw);
                }
            }
            changed = Some([l, t, r - l, b - t]);
        }
    }
    changed
}

#[cfg(test)]
#[path = "image_tools_tests.rs"]
mod tests;
