//! Local whiteboard: object-based ink, shapes and notes on a pannable canvas.
use base64::Engine as _;
use egui::{Color32, Pos2, Rect, RichText, Sense, Shape, Stroke, TextureHandle, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

const MAX_OBJECTS: usize = 3_000;
const MAX_POINTS: usize = 20_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum InkStyle {
    Pencil,
    #[default]
    Pen,
    Marker,
    Brush,
    Highlighter,
}

impl InkStyle {
    const ALL: [Self; 5] = [
        Self::Pencil,
        Self::Pen,
        Self::Marker,
        Self::Brush,
        Self::Highlighter,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Pencil => "Pencil",
            Self::Pen => "Pen",
            Self::Marker => "Marker",
            Self::Brush => "Brush",
            Self::Highlighter => "Highlighter",
        }
    }

    fn stroke(self, size: f32) -> (f32, u8) {
        match self {
            Self::Pencil => ((size * 0.55).max(1.0), 210),
            Self::Pen => (size, 255),
            Self::Marker => ((size * 2.8).max(7.0), 185),
            Self::Brush => ((size * 2.0).max(4.0), 235),
            Self::Highlighter => ((size * 4.0).max(12.0), 75),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Select,
    Ink(InkStyle),
    Eraser,
    Shape(ShapeKind),
    Note,
    Hand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ShapeKind {
    Line,
    Rectangle,
    Ellipse,
    ArrowLine,
    Arrow,
    RoundedRectangle,
    Curve,
    Triangle,
    Pentagon,
    Diamond,
    Capsule,
    Parallelogram,
    RightTriangle,
    Hexagon,
    Star,
    Callout,
}

impl ShapeKind {
    const ALL: [Self; 16] = [
        Self::Line,
        Self::Rectangle,
        Self::ArrowLine,
        Self::Arrow,
        Self::Ellipse,
        Self::RoundedRectangle,
        Self::Curve,
        Self::Triangle,
        Self::Pentagon,
        Self::Diamond,
        Self::Capsule,
        Self::Parallelogram,
        Self::RightTriangle,
        Self::Hexagon,
        Self::Star,
        Self::Callout,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Line => "Line",
            Self::Rectangle => "Rectangle",
            Self::Ellipse => "Ellipse",
            Self::ArrowLine => "Arrow line",
            Self::Arrow => "Arrow",
            Self::RoundedRectangle => "Round rect",
            Self::Curve => "Curve",
            Self::Triangle => "Triangle",
            Self::Pentagon => "Pentagon",
            Self::Diamond => "Diamond",
            Self::Capsule => "Capsule",
            Self::Parallelogram => "Parallelogram",
            Self::RightTriangle => "Right triangle",
            Self::Hexagon => "Hexagon",
            Self::Star => "Star",
            Self::Callout => "Callout",
        }
    }

    fn is_open(self) -> bool {
        matches!(self, Self::Line | Self::ArrowLine | Self::Curve)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Kind {
    Ink {
        points: Vec<[f32; 2]>,
        color: [u8; 3],
        width: f32,
        opacity: u8,
        #[serde(default)]
        style: InkStyle,
    },
    Shape {
        shape: ShapeKind,
        size: [f32; 2],
        color: [u8; 3],
        width: f32,
        filled: bool,
    },
    Note {
        text: String,
        size: [f32; 2],
    },
    Image {
        data: String,
        mime: String,
        size: [f32; 2],
    },
}

#[derive(Clone, Serialize, Deserialize)]
struct Object {
    id: u64,
    position: [f32; 2],
    rotation: f32,
    #[serde(default)]
    flip_x: bool,
    #[serde(default)]
    flip_y: bool,
    kind: Kind,
}

#[derive(Clone, Serialize, Deserialize)]
struct Board {
    id: u64,
    title: String,
    objects: Vec<Object>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct BoardFile {
    version: u32,
    next_id: u64,
    active: u64,
    boards: Vec<Board>,
}

impl Default for BoardFile {
    fn default() -> Self {
        Self {
            version: 1,
            next_id: 2,
            active: 1,
            boards: vec![Board {
                id: 1,
                title: "Untitled board".into(),
                objects: Vec::new(),
            }],
        }
    }
}

struct Draft {
    start: [f32; 2],
    points: Vec<[f32; 2]>,
}

struct Marquee {
    start: Vec2,
    end: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionHandle {
    Corner(usize),
    Rotate,
}

struct SelectionGeometry {
    local_bounds: [f32; 4],
    corners: [Pos2; 4],
    top_middle: Pos2,
    rotate_handle: Pos2,
}

struct TransformDrag {
    initial: Object,
    handle: SelectionHandle,
    start_pointer: Vec2,
    local_bounds: [f32; 4],
}

#[derive(Clone, Copy)]
enum ExportFormat {
    Svg,
    Png,
}

pub(crate) struct Whiteboard {
    data: BoardFile,
    library_open: bool,
    has_saved_boards: bool,
    tool: Tool,
    ink_style: InkStyle,
    color: [u8; 3],
    width: f32,
    filled: bool,
    selected: Option<u64>,
    selected_extra: Vec<u64>,
    sidebar_open: bool,
    zoom: f32,
    pan: Vec2,
    draft: Option<Draft>,
    marquee: Option<Marquee>,
    moving: bool,
    transform: Option<TransformDrag>,
    history: Vec<Board>,
    future: Vec<Board>,
    export_picker: Option<mpsc::Receiver<Option<(PathBuf, ExportFormat)>>>,
    image_picker: Option<mpsc::Receiver<Option<PathBuf>>>,
    textures: HashMap<u64, TextureHandle>,
    notice: Option<String>,
    save_blocked: bool,
    save_failed: bool,
    delete_pending: bool,
    renaming_board: bool,
    rename_focus_pending: bool,
    note_editing: Option<u64>,
    last_edit: Option<Instant>,
}

impl Default for Whiteboard {
    fn default() -> Self {
        Self {
            data: BoardFile::default(),
            library_open: false,
            has_saved_boards: false,
            tool: Tool::Ink(InkStyle::Pen),
            ink_style: InkStyle::Pen,
            color: [33, 39, 47],
            width: 3.0,
            filled: false,
            selected: None,
            selected_extra: Vec::new(),
            sidebar_open: true,
            zoom: 1.0,
            pan: Vec2::ZERO,
            draft: None,
            marquee: None,
            moving: false,
            transform: None,
            history: Vec::new(),
            future: Vec::new(),
            export_picker: None,
            image_picker: None,
            textures: HashMap::new(),
            notice: None,
            save_blocked: false,
            save_failed: false,
            delete_pending: false,
            renaming_board: false,
            rename_focus_pending: false,
            note_editing: None,
            last_edit: None,
        }
    }
}

fn store_path() -> Option<PathBuf> {
    if cfg!(test) || std::env::var_os("POLYMATH_NO_PREFS").is_some() {
        return None;
    }
    if let Some(path) = std::env::var_os("POLYMATH_PREFS_PATH") {
        return Some(PathBuf::from(path).with_file_name("whiteboards.json"));
    }
    crate::platform_paths::data_dir().map(|p| p.join("whiteboards.json"))
}

impl Whiteboard {
    pub(crate) fn load(&mut self) {
        self.library_open = true;
        let Some(path) = store_path() else { return };
        self.load_from_path(&path);
    }

    fn load_from_path(&mut self, path: &std::path::Path) {
        self.library_open = true;
        let meta = match fs::metadata(path) {
            Ok(meta) => meta,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => {
                self.save_blocked = true;
                self.notice = Some(format!(
                    "Could not open saved whiteboards: {error}. The original file is untouched."
                ));
                return;
            }
        };
        if meta.len() > 32 * 1024 * 1024 {
            self.notice = Some(
                "Saved whiteboards are too large to open. The original file is untouched.".into(),
            );
            self.save_blocked = true;
            return;
        }
        match fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<BoardFile>(&bytes).map_err(|error| error.to_string())
            }) {
            Ok(data)
                if data.version == 1
                    && !data.boards.is_empty()
                    && data.boards.len() <= 100
                    && data.boards.iter().all(|board| {
                        board.title.len() <= 200
                            && board.objects.len() <= MAX_OBJECTS
                            && board.objects.iter().all(Object::valid)
                    }) =>
            {
                self.data = data;
                self.has_saved_boards = true;
                if !self
                    .data
                    .boards
                    .iter()
                    .any(|board| board.id == self.data.active)
                {
                    self.data.active = self.data.boards[0].id;
                }
                let highest = self
                    .data
                    .boards
                    .iter()
                    .flat_map(|board| {
                        std::iter::once(board.id)
                            .chain(board.objects.iter().map(|object| object.id))
                    })
                    .max()
                    .unwrap_or(0);
                self.data.next_id = self.data.next_id.max(highest.saturating_add(1));
            }
            Ok(_) => {
                self.save_blocked = true;
                self.notice = Some(
                    "Whiteboard data has an unsupported format. The original file is untouched."
                        .into(),
                );
            }
            Err(error) => {
                self.save_blocked = true;
                self.notice = Some(format!(
                    "Could not load whiteboards: {error}. The original file is untouched."
                ));
            }
        }
    }

    pub(crate) fn save(&mut self) {
        if self.save_blocked {
            self.save_failed = true;
            return;
        }
        let Some(path) = store_path() else { return };
        self.save_to_path(&path);
    }

    fn save_to_path(&mut self, path: &std::path::Path) {
        if self.save_blocked {
            self.save_failed = true;
            return;
        }
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let bytes = serde_json::to_vec(&self.data)?;
            if bytes.len() > 32 * 1024 * 1024 {
                return Err("Whiteboards exceed the 32 MB save limit".into());
            }
            let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
            let mut options = fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options.open(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            fs::rename(tmp, path)?;
            Ok(())
        })();
        match result {
            Ok(()) => {
                self.save_failed = false;
                self.last_edit = None;
                self.has_saved_boards = true;
            }
            Err(error) => {
                self.save_failed = true;
                self.notice = Some(format!("Could not save whiteboards: {error}"));
            }
        }
    }

    pub(crate) fn has_unsaved_work(&self) -> bool {
        self.save_failed || self.last_edit.is_some()
    }

    fn board(&self) -> &Board {
        self.data
            .boards
            .iter()
            .find(|board| board.id == self.data.active)
            .unwrap_or(&self.data.boards[0])
    }
    fn board_mut(&mut self) -> &mut Board {
        let index = self
            .data
            .boards
            .iter()
            .position(|board| board.id == self.data.active)
            .unwrap_or(0);
        &mut self.data.boards[index]
    }
    fn remember(&mut self) {
        if self.history.len() == 12 {
            self.history.remove(0);
        }
        self.history.push(self.board().clone());
        self.future.clear();
    }
    fn undo(&mut self) {
        if let Some(previous) = self.history.pop() {
            self.future.push(self.board().clone());
            *self.board_mut() = previous;
            self.selected = None;
            self.selected_extra.clear();
            self.marquee = None;
            self.transform = None;
            self.save();
        }
    }
    fn redo(&mut self) {
        if let Some(next) = self.future.pop() {
            self.history.push(self.board().clone());
            *self.board_mut() = next;
            self.selected = None;
            self.selected_extra.clear();
            self.marquee = None;
            self.transform = None;
            self.save();
        }
    }
    fn add_object(&mut self, position: [f32; 2], kind: Kind) {
        if self.board().objects.len() >= MAX_OBJECTS {
            self.notice = Some("This board has reached its object limit.".into());
            return;
        }
        self.remember();
        let id = self.data.next_id;
        self.data.next_id = id.saturating_add(1);
        self.board_mut().objects.push(Object {
            id,
            position,
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            kind,
        });
        self.selected = Some(id);
        self.selected_extra.clear();
        self.save();
    }
    fn active_object_mut(&mut self) -> Option<&mut Object> {
        let selected = self.selected?;
        self.board_mut()
            .objects
            .iter_mut()
            .find(|object| object.id == selected)
    }
    fn active_object(&self) -> Option<&Object> {
        let selected = self.selected?;
        self.board()
            .objects
            .iter()
            .find(|object| object.id == selected)
    }
    fn selected_ids(&self) -> Vec<u64> {
        self.selected
            .into_iter()
            .chain(self.selected_extra.iter().copied())
            .collect()
    }
    fn set_selection(&mut self, ids: Vec<u64>) {
        self.selected = ids.first().copied();
        self.selected_extra = ids.into_iter().skip(1).collect();
    }
    fn new_board(&mut self) {
        if self.data.boards.len() >= 100 {
            self.notice = Some("You can keep up to 100 boards.".into());
            return;
        }
        let id = self.data.next_id;
        self.data.next_id = id.saturating_add(1);
        self.data.active = id;
        self.data.boards.push(Board {
            id,
            title: format!("Board {}", self.data.boards.len() + 1),
            objects: Vec::new(),
        });
        self.history.clear();
        self.future.clear();
        self.selected = None;
        self.selected_extra.clear();
        self.marquee = None;
        self.transform = None;
        self.renaming_board = false;
        self.pan = Vec2::ZERO;
        self.zoom = 1.0;
        self.textures.clear();
        self.save();
    }

    fn start_new_board(&mut self) {
        if self.has_saved_boards {
            self.new_board();
        } else {
            self.save();
        }
        self.library_open = false;
        self.renaming_board = true;
        self.rename_focus_pending = true;
        self.sidebar_open = true;
    }

    fn open_board(&mut self, id: u64) {
        self.select_board(id);
        self.library_open = false;
    }
    fn select_board(&mut self, id: u64) {
        if self.data.active != id {
            self.data.active = id;
            self.history.clear();
            self.future.clear();
            self.selected = None;
            self.selected_extra.clear();
            self.marquee = None;
            self.transform = None;
            self.renaming_board = false;
            self.pan = Vec2::ZERO;
            self.zoom = 1.0;
            self.textures.clear();
            self.save();
        }
    }
    fn delete_board(&mut self) {
        if self.data.boards.len() == 1 {
            self.remember();
            self.board_mut().objects.clear();
        } else {
            let active = self.data.active;
            self.data.boards.retain(|board| board.id != active);
            self.data.active = self.data.boards[0].id;
            self.history.clear();
            self.future.clear();
        }
        self.selected = None;
        self.selected_extra.clear();
        self.marquee = None;
        self.transform = None;
        self.renaming_board = false;
        self.textures.clear();
        self.save();
    }

    pub(crate) fn tick(&mut self, ctx: &egui::Context) {
        if let Some(edited) = self.last_edit {
            let delay = Duration::from_millis(700);
            if edited.elapsed() >= delay {
                self.last_edit = None;
                self.save();
            } else {
                ctx.request_repaint_after(delay - edited.elapsed());
            }
        }
        if let Some(receiver) = &self.image_picker {
            match receiver.try_recv() {
                Ok(Some(path)) => {
                    self.image_picker = None;
                    if let Err(error) = self.add_image_path(&path) {
                        self.notice = Some(error);
                    }
                    ctx.request_repaint();
                }
                Ok(None) | Err(mpsc::TryRecvError::Disconnected) => self.image_picker = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(receiver) = &self.export_picker {
            match receiver.try_recv() {
                Ok(Some((path, format))) => {
                    self.export_picker = None;
                    let result = match format {
                        ExportFormat::Svg => {
                            fs::write(&path, self.svg()).map_err(|error| error.to_string())
                        }
                        ExportFormat::Png => self.write_png(&path),
                    };
                    match result {
                        Ok(()) => self.notice = Some(format!("Exported {}", path.display())),
                        Err(error) => {
                            self.notice = Some(format!("Could not export board: {error}"))
                        }
                    }
                    ctx.request_repaint();
                }
                Ok(None) | Err(mpsc::TryRecvError::Disconnected) => self.export_picker = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn schedule_save(&mut self, ctx: &egui::Context) {
        self.last_edit = Some(Instant::now());
        ctx.request_repaint_after(Duration::from_millis(700));
    }

    fn export(&mut self, frame: &eframe::Frame, ctx: &egui::Context, format: ExportFormat) {
        if self.export_picker.is_some() {
            return;
        }
        let extension = match format {
            ExportFormat::Svg => "svg",
            ExportFormat::Png => "png",
        };
        let name = format!(
            "{}.{}",
            self.board().title.replace(['/', ':'], "-"),
            extension
        );
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title(format!("Export whiteboard as {}", extension.to_uppercase()))
            .add_filter("Image", &[extension])
            .set_file_name(&name);
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Whiteboard export picker".into())
            .spawn(move || {
                let path =
                    pollster::block_on(dialog.save_file()).map(|file| file.path().to_path_buf());
                let _ = sender.send(path.map(|path| (path, format)));
                wake.request_repaint();
            }) {
            Ok(_) => self.export_picker = Some(receiver),
            Err(error) => self.notice = Some(format!("Could not open export picker: {error}")),
        }
    }

    fn pick_image(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        if self.image_picker.is_some() {
            return;
        }
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(frame)
            .set_title("Add image to whiteboard")
            .add_filter("Images", &["png", "jpg", "jpeg", "webp"]);
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        match std::thread::Builder::new()
            .name("Whiteboard image picker".into())
            .spawn(move || {
                let path =
                    pollster::block_on(dialog.pick_file()).map(|file| file.path().to_path_buf());
                let _ = sender.send(path);
                wake.request_repaint();
            }) {
            Ok(_) => self.image_picker = Some(receiver),
            Err(error) => self.notice = Some(format!("Could not open image picker: {error}")),
        }
    }

    pub(crate) fn add_image_path(&mut self, path: &Path) -> Result<(), String> {
        let meta = fs::metadata(path).map_err(|error| error.to_string())?;
        if !meta.is_file() || meta.len() > 5 * 1024 * 1024 {
            return Err("Choose an image under 5 MB.".into());
        }
        let bytes = fs::read(path).map_err(|error| error.to_string())?;
        let format = image::guess_format(&bytes).map_err(|error| error.to_string())?;
        let mime = match format {
            image::ImageFormat::Png => "image/png",
            image::ImageFormat::Jpeg => "image/jpeg",
            image::ImageFormat::WebP => "image/webp",
            _ => return Err("Whiteboard accepts PNG, JPEG and WebP images.".into()),
        };
        let decoded = image::load_from_memory_with_format(&bytes, format)
            .map_err(|error| error.to_string())?;
        if decoded.width() > 6_000 || decoded.height() > 6_000 {
            return Err("Image dimensions exceed 6000 pixels.".into());
        }
        let total: usize = self
            .data
            .boards
            .iter()
            .flat_map(|board| &board.objects)
            .filter_map(|object| {
                if let Kind::Image { data, .. } = &object.kind {
                    Some(data.len())
                } else {
                    None
                }
            })
            .sum();
        if total.saturating_add(bytes.len() * 4 / 3) > 20 * 1024 * 1024 {
            return Err("Whiteboards can hold up to 20 MB of embedded images.".into());
        }
        let scale = (480.0 / decoded.width().max(decoded.height()) as f32).min(1.0);
        let size = [
            decoded.width() as f32 * scale,
            decoded.height() as f32 * scale,
        ];
        let position = [
            -self.pan.x / self.zoom - size[0] / 2.0,
            -self.pan.y / self.zoom - size[1] / 2.0,
        ];
        self.add_object(
            position,
            Kind::Image {
                data: base64::engine::general_purpose::STANDARD.encode(bytes),
                mime: mime.into(),
                size,
            },
        );
        Ok(())
    }

    fn ensure_textures(&mut self, ctx: &egui::Context) {
        let missing: Vec<_> = self
            .board()
            .objects
            .iter()
            .filter_map(|object| {
                if self.textures.contains_key(&object.id) {
                    return None;
                }
                if let Kind::Image { data, .. } = &object.kind {
                    Some((object.id, data.clone()))
                } else {
                    None
                }
            })
            .collect();
        for (id, data) in missing {
            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data)
                && let Ok(image) = image::load_from_memory(&bytes)
            {
                let rgba = image.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let texture = ctx.load_texture(
                    format!("whiteboard-image-{id}"),
                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()),
                    egui::TextureOptions::LINEAR,
                );
                self.textures.insert(id, texture);
            }
        }
    }

    fn ink_picker(&mut self, ui: &mut egui::Ui, dark: bool, accent: Color32) {
        let chrome = crate::ui_kit::chrome(dark);
        let active = matches!(self.tool, Tool::Ink(_));
        let button = ui
            .add(
                egui::Button::image_and_text(
                    crate::icons::image("pencil", 16.0, if active { accent } else { chrome.ink }),
                    self.ink_style.label(),
                )
                .fill(if active {
                    chrome
                        .surface
                        .lerp_to_gamma(accent, if dark { 0.24 } else { 0.12 })
                } else {
                    chrome.surface
                })
                .stroke(Stroke::NONE)
                .corner_radius(8)
                .min_size(vec2(90.0, 34.0)),
            )
            .on_hover_text("Choose an ink tool");
        egui::Popup::menu(&button)
            .frame(crate::ui_kit::modal_frame(dark).inner_margin(egui::Margin::same(8)))
            .show(|ui| {
                ui.set_min_width(185.0);
                ui.label(
                    RichText::new("INK TOOLS")
                        .size(10.0)
                        .strong()
                        .color(chrome.muted),
                );
                ui.add_space(5.0);
                for style in InkStyle::ALL {
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(185.0, 37.0), Sense::click());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            true,
                            format!("Use {}", style.label()),
                        )
                    });
                    let selected = self.ink_style == style;
                    let fill = if selected {
                        chrome
                            .surface
                            .lerp_to_gamma(accent, if dark { 0.24 } else { 0.12 })
                    } else if response.hovered() || response.has_focus() {
                        chrome.hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, 7, fill);
                    if response.has_focus() {
                        ui.painter().rect_stroke(
                            rect,
                            7,
                            Stroke::new(1.5, accent),
                            egui::StrokeKind::Inside,
                        );
                    }
                    let (width, opacity) = style.stroke(3.0);
                    let sample_color = Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        opacity,
                    );
                    let from = rect.left_center() + vec2(15.0, 0.0);
                    let to = from + vec2(29.0, 0.0);
                    ui.painter()
                        .line_segment([from, to], Stroke::new(width.min(11.0), sample_color));
                    ui.painter().text(
                        rect.left_center() + vec2(58.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        style.label(),
                        egui::FontId::proportional(12.0),
                        chrome.ink,
                    );
                    if selected {
                        ui.painter().circle_filled(
                            rect.right_center() - vec2(13.0, 0.0),
                            3.0,
                            accent,
                        );
                    }
                    if response.on_hover_text(style.label()).clicked() {
                        self.ink_style = style;
                        self.tool = Tool::Ink(style);
                        ui.close();
                    }
                }
            });
    }

    fn shape_picker(&mut self, ui: &mut egui::Ui, dark: bool, accent: Color32) {
        let chrome = crate::ui_kit::chrome(dark);
        let active = matches!(self.tool, Tool::Shape(_));
        let button = ui
            .add(
                egui::Button::image_and_text(
                    crate::icons::image("square", 16.0, if active { accent } else { chrome.ink }),
                    "Shapes",
                )
                .fill(if active {
                    chrome
                        .surface
                        .lerp_to_gamma(accent, if dark { 0.24 } else { 0.12 })
                } else {
                    chrome.surface
                })
                .stroke(Stroke::NONE)
                .corner_radius(8)
                .min_size(vec2(82.0, 34.0)),
            )
            .on_hover_text("Choose a shape");
        egui::Popup::menu(&button)
            .frame(crate::ui_kit::modal_frame(dark).inner_margin(egui::Margin::same(8)))
            .show(|ui| {
                ui.set_min_width(ui.available_width().min(344.0));
                ui.label(
                    RichText::new("SHAPES")
                        .size(10.0)
                        .strong()
                        .color(chrome.muted),
                );
                ui.add_space(5.0);
                egui::Grid::new("whiteboard-shape-picker")
                    .num_columns(4)
                    .spacing(vec2(6.0, 6.0))
                    .show(ui, |ui| {
                        for (index, shape) in ShapeKind::ALL.into_iter().enumerate() {
                            let (rect, response) =
                                ui.allocate_exact_size(vec2(78.0, 67.0), Sense::click());
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    true,
                                    format!("Draw {}", shape.label()),
                                )
                            });
                            let selected = self.tool == Tool::Shape(shape);
                            let fill = if selected {
                                chrome
                                    .surface
                                    .lerp_to_gamma(accent, if dark { 0.24 } else { 0.12 })
                            } else if response.hovered() || response.has_focus() {
                                chrome.hover
                            } else {
                                chrome.surface
                            };
                            ui.painter().rect_filled(rect, 8, fill);
                            if selected || response.has_focus() {
                                ui.painter().rect_stroke(
                                    rect,
                                    8,
                                    Stroke::new(1.0, accent),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let preview = Object {
                                id: 0,
                                position: [0.0, 0.0],
                                rotation: 0.0,
                                flip_x: false,
                                flip_y: false,
                                kind: Kind::Shape {
                                    shape,
                                    size: [34.0, 25.0],
                                    color: [accent.r(), accent.g(), accent.b()],
                                    width: 2.0,
                                    filled: shape == ShapeKind::Arrow,
                                },
                            };
                            paint_object(
                                ui.painter(),
                                &preview,
                                pos2(rect.center().x - 17.0, rect.top() + 9.0),
                                1.0,
                                None,
                            );
                            ui.painter().text(
                                rect.center_bottom() + vec2(0.0, -6.0),
                                egui::Align2::CENTER_BOTTOM,
                                shape.label(),
                                egui::FontId::proportional(9.5),
                                chrome.ink,
                            );
                            if response.clicked() {
                                self.tool = Tool::Shape(shape);
                                if shape == ShapeKind::Arrow {
                                    self.filled = true;
                                }
                                ui.close();
                            }
                            response.on_hover_text(shape.label());
                            if index % 4 == 3 {
                                ui.end_row();
                            }
                        }
                    });
            });
    }

    fn show_library(&mut self, ui: &mut egui::Ui, dark: bool) {
        let chrome = crate::ui_kit::chrome(dark);
        let accent = crate::Workspace::Whiteboard.accent(dark);
        ui.painter().rect_filled(ui.max_rect(), 0, chrome.canvas);
        egui::ScrollArea::vertical()
            .id_salt("whiteboard-library")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mobile = crate::mobile::enabled(ui.ctx());
                let width = if mobile {
                    (ui.available_width() - 24.0).max(100.0)
                } else {
                    (ui.available_width() - 48.0).clamp(300.0, 850.0)
                };
                let inset = ((ui.available_width() - width) / 2.0).max(0.0);
                ui.add_space(26.0);
                ui.horizontal(|ui| {
                    ui.add_space(inset);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        ui.with_layout(
                            if mobile {
                                egui::Layout::top_down(egui::Align::Min)
                            } else {
                                egui::Layout::left_to_right(egui::Align::Center)
                            },
                            |ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("Whiteboards").size(28.0).strong());
                                    ui.label(
                                        RichText::new("Your boards are saved on this device.")
                                            .size(13.0)
                                            .color(chrome.muted),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add_enabled(
                                                !self.save_blocked,
                                                egui::Button::new(
                                                    RichText::new("New board").size(14.0).color(
                                                        if dark {
                                                            chrome.canvas
                                                        } else {
                                                            Color32::WHITE
                                                        },
                                                    ),
                                                )
                                                .fill(accent)
                                                .stroke(Stroke::NONE)
                                                .min_size(vec2(120.0, 38.0)),
                                            )
                                            .clicked()
                                        {
                                            self.start_new_board();
                                        }
                                    },
                                );
                            },
                        );
                        ui.add_space(24.0);
                        if let Some(notice) = &self.notice {
                            ui.label(RichText::new(notice).color(accent));
                            ui.add_space(14.0);
                        }
                        ui.label(
                            RichText::new(if self.has_saved_boards {
                                "SAVED BOARDS"
                            } else {
                                "GET STARTED"
                            })
                            .size(11.0)
                            .strong()
                            .color(chrome.muted),
                        );
                        ui.add_space(9.0);
                        if !self.has_saved_boards {
                            egui::Frame::new()
                                .fill(chrome.surface)
                                .stroke(Stroke::new(1.0, chrome.line))
                                .corner_radius(12)
                                .inner_margin(egui::Margin::same(20))
                                .show(ui, |ui| {
                                    ui.set_min_width(width - 40.0);
                                    ui.label(
                                        RichText::new("A fresh canvas is ready")
                                            .size(17.0)
                                            .strong(),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                RichText::new(if self.save_blocked {
                                    "Resolve the saved-board error before creating another board."
                                } else {
                                    "Create a board to draw, write notes and add images."
                                })
                                .color(chrome.muted),
                            );
                                });
                            return;
                        }
                        let boards: Vec<(u64, String, usize)> = self
                            .data
                            .boards
                            .iter()
                            .map(|board| (board.id, board.title.clone(), board.objects.len()))
                            .collect();
                        for (id, title, object_count) in boards {
                            let max_chars = (((width - 220.0) / 8.0) as usize).clamp(12, 60);
                            let display_title = if title.chars().count() > max_chars {
                                format!(
                                    "{}…",
                                    title.chars().take(max_chars - 1).collect::<String>()
                                )
                            } else {
                                title.clone()
                            };
                            let (rect, response) =
                                ui.allocate_exact_size(vec2(width, 76.0), Sense::hover());
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Label,
                                    ui.is_enabled(),
                                    title.clone(),
                                )
                            });
                            ui.painter().rect_filled(rect, 10, chrome.surface);
                            ui.painter().rect_stroke(
                                rect,
                                10,
                                Stroke::new(1.0, chrome.line),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                rect.left_top() + vec2(16.0, 25.0),
                                egui::Align2::LEFT_CENTER,
                                &display_title,
                                egui::FontId::proportional(15.0),
                                chrome.ink,
                            );
                            ui.painter().text(
                                rect.left_top() + vec2(16.0, 52.0),
                                egui::Align2::LEFT_CENTER,
                                format!(
                                    "{} {}{}",
                                    object_count,
                                    if object_count == 1 { "item" } else { "items" },
                                    if self.data.active == id {
                                        " · Last open"
                                    } else {
                                        ""
                                    }
                                ),
                                egui::FontId::proportional(11.0),
                                chrome.muted,
                            );
                            let open_rect = Rect::from_min_size(
                                pos2(rect.right() - 92.0, rect.center().y - 17.0),
                                vec2(76.0, 34.0),
                            );
                            let rename_rect = open_rect.translate(vec2(-84.0, 0.0));
                            if ui
                                .place(
                                    open_rect,
                                    egui::Button::new(
                                        RichText::new("Open").size(13.0).color(if dark {
                                            chrome.canvas
                                        } else {
                                            Color32::WHITE
                                        }),
                                    )
                                    .fill(accent)
                                    .stroke(Stroke::NONE),
                                )
                                .on_hover_text(format!("Open {title}"))
                                .clicked()
                            {
                                self.open_board(id);
                            }
                            if ui
                                .place(rename_rect, egui::Button::new("Rename"))
                                .on_hover_text(format!("Rename {title}"))
                                .clicked()
                            {
                                self.open_board(id);
                                self.renaming_board = true;
                                self.rename_focus_pending = true;
                                self.sidebar_open = true;
                            }
                            ui.add_space(8.0);
                        }
                    });
                });
            });
    }

    fn show_mobile(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        let chrome = crate::ui_kit::chrome(dark);
        let ctx = ui.ctx().clone();
        let sheet_id = egui::Id::new("mobile-board-sheet");
        let mut sheet = ctx.data(|d| d.get_temp::<String>(sheet_id));
        polymath_mobile_ui::apply_scroll_style(ui);
        egui::Panel::top("mobile-board-header")
            .frame(egui::Frame::NONE.fill(chrome.surface).inner_margin(8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_sized([88.0, 48.0], egui::Button::new("All boards").frame(false))
                        .clicked()
                    {
                        self.save();
                        if !self.save_failed {
                            self.library_open = true;
                        }
                    }
                    ui.add_sized(
                        [(ui.available_width() - 64.0).max(1.0), 48.0],
                        egui::Label::new(RichText::new(self.board().title.clone()).strong())
                            .truncate(),
                    );
                    if ui
                        .add_sized([56.0, 48.0], egui::Button::new("More").frame(false))
                        .clicked()
                    {
                        sheet = Some("Board actions".into());
                    }
                });
            });
        egui::Panel::bottom("mobile-board-tools")
            .frame(egui::Frame::NONE.fill(chrome.surface).inner_margin(8))
            .show(ui, |ui| {
                let width = ((ui.available_width() - 24.0) / 4.0).max(48.0);
                ui.horizontal(|ui| {
                    for (tool, label) in [
                        (Tool::Select, "Select"),
                        (Tool::Hand, "Pan"),
                        (Tool::Ink(self.ink_style), "Draw"),
                    ] {
                        if ui
                            .add_sized(
                                [width, 48.0],
                                egui::Button::new(label)
                                    .selected(self.tool == tool)
                                    .frame(false),
                            )
                            .clicked()
                        {
                            self.tool = tool;
                        }
                    }
                    if ui
                        .add_sized([width, 48.0], egui::Button::new("Tools").frame(false))
                        .clicked()
                    {
                        sheet = Some("Drawing tools".into());
                    }
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                self.canvas(ui, ui.available_size().max(vec2(1.0, 1.0)), dark);
            });
        if let Some(title) = sheet.clone() {
            let mut chosen = false;
            let dismiss = crate::ui_kit::mobile_action_sheet(
                &ctx,
                sheet_id.with(("modal", &title)),
                &title,
                None,
                dark,
                |ui| {
                    polymath_mobile_ui::apply_control_style(ui);
                    if title == "Drawing tools" {
                        for (tool, label, icon) in [
                            (Tool::Select, "Select objects", "mouse-pointer-2"),
                            (Tool::Hand, "Pan canvas", "hand"),
                            (Tool::Note, "Sticky note", "sticky-note"),
                            (Tool::Eraser, "Eraser", "eraser"),
                        ] {
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                label,
                                icon,
                                None,
                                self.tool == tool,
                                dark,
                            )
                            .clicked()
                            {
                                self.tool = tool;
                                chosen = true;
                            }
                        }
                        ui.separator();
                        ui.label(RichText::new("Ink").strong().color(chrome.muted));
                        for ink in InkStyle::ALL {
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                ink.label(),
                                "pencil",
                                None,
                                self.tool == Tool::Ink(ink),
                                dark,
                            )
                            .clicked()
                            {
                                self.ink_style = ink;
                                self.tool = Tool::Ink(ink);
                                chosen = true;
                            }
                        }
                        ui.separator();
                        ui.label(RichText::new("Shapes").strong().color(chrome.muted));
                        for shape in ShapeKind::ALL {
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                shape.label(),
                                "square",
                                None,
                                self.tool == Tool::Shape(shape),
                                dark,
                            )
                            .clicked()
                            {
                                self.tool = Tool::Shape(shape);
                                chosen = true;
                            }
                        }
                        ui.separator();
                        ui.label(RichText::new("Stroke and color").strong());
                        ui.add(egui::Slider::new(&mut self.width, 1.0..=24.0).text("Width"));
                        ui.checkbox(&mut self.filled, "Fill shapes");
                        for (channel, label) in self.color.iter_mut().zip(["Red", "Green", "Blue"])
                        {
                            ui.add(egui::Slider::new(channel, 0..=255).text(label));
                        }
                    } else if title == "Board properties" {
                        self.sidebar(ui, dark);
                    } else if title == "Remove board" {
                        ui.label("This removes the board's drawings, notes and images.");
                        let label = if self.data.boards.len() == 1 {
                            "Clear board"
                        } else {
                            "Delete board"
                        };
                        if crate::ui_kit::mobile_action_row(ui, label, "trash-2", None, false, dark)
                            .clicked()
                        {
                            self.delete_board();
                            chosen = true;
                        }
                    } else {
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            "New board",
                            "plus",
                            None,
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            self.new_board();
                            chosen = true;
                        }
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            "Remove board…",
                            "trash-2",
                            Some("Review before clearing or deleting"),
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            sheet = Some("Remove board".into());
                        }
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            "Save board",
                            "save",
                            None,
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            self.save();
                            chosen = true;
                        }
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            "Add image",
                            "image",
                            None,
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            self.pick_image(frame, &ctx);
                            chosen = true;
                        }
                        if crate::ui_kit::mobile_action_row(
                            ui,
                            "Board properties",
                            "sliders-horizontal",
                            Some("Rename, selection and arrangement"),
                            false,
                            dark,
                        )
                        .clicked()
                        {
                            sheet = Some("Board properties".into());
                        }
                        for (label, format) in [
                            ("Export PNG", ExportFormat::Png),
                            ("Export SVG", ExportFormat::Svg),
                        ] {
                            if crate::ui_kit::mobile_action_row(
                                ui,
                                label,
                                "move-right",
                                None,
                                false,
                                dark,
                            )
                            .clicked()
                            {
                                self.export(frame, &ctx, format);
                                chosen = true;
                            }
                        }
                        ui.separator();
                        if ui
                            .add_enabled_ui(!self.history.is_empty(), |ui| {
                                crate::ui_kit::mobile_action_row(
                                    ui, "Undo", "undo-2", None, false, dark,
                                )
                            })
                            .inner
                            .clicked()
                        {
                            self.undo();
                            chosen = true;
                        }
                        if ui
                            .add_enabled_ui(!self.future.is_empty(), |ui| {
                                crate::ui_kit::mobile_action_row(
                                    ui, "Redo", "redo-2", None, false, dark,
                                )
                            })
                            .inner
                            .clicked()
                        {
                            self.redo();
                            chosen = true;
                        }
                    }
                },
            );
            if dismiss || chosen {
                sheet = None;
            }
        }
        ctx.data_mut(|d| {
            if let Some(sheet) = sheet {
                d.insert_temp(sheet_id, sheet);
            } else {
                d.remove::<String>(sheet_id);
            }
        });
        if let Some(notice) = self.notice.clone() {
            if crate::ui_kit::mobile_action_sheet(
                &ctx,
                sheet_id.with("notice"),
                "Whiteboard",
                None,
                dark,
                |ui| {
                    ui.label(notice);
                },
            ) {
                self.notice = None;
            }
        }
    }

    pub(crate) fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, dark: bool) {
        let chrome = crate::ui_kit::chrome(dark);
        let accent = crate::Workspace::Whiteboard.accent(dark);
        ui.visuals_mut().override_text_color = Some(chrome.ink);
        if ui
            .ctx()
            .input(|input| input.modifiers.command && input.key_pressed(egui::Key::S))
        {
            self.save();
        }
        if self.library_open {
            self.show_library(ui, dark);
            return;
        }
        if crate::mobile::enabled(ui.ctx()) {
            self.show_mobile(ui, frame, dark);
            return;
        }
        let height = ui.available_height();
        let header = egui::Frame::new()
            .fill(chrome.surface)
            .stroke(Stroke::new(1.0, chrome.line))
            .inner_margin(egui::Margin::symmetric(14, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if ui.button("All boards").clicked() {
                        self.save();
                        if !self.save_failed {
                            self.library_open = true;
                            self.renaming_board = false;
                        }
                    }
                    ui.separator();
                    if crate::theme_button::icon(
                        ui,
                        "panel-left",
                        "Show or hide boards",
                        dark,
                        self.sidebar_open,
                        accent,
                    )
                    .clicked()
                    {
                        self.sidebar_open = !self.sidebar_open;
                    }
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            RichText::new("WHITEBOARD")
                                .size(10.0)
                                .strong()
                                .color(accent),
                        );
                        ui.label(
                            RichText::new(self.board().title.clone())
                                .size(17.0)
                                .strong(),
                        );
                    });
                    if ui.small_button("Rename").clicked() {
                        self.renaming_board = true;
                        self.rename_focus_pending = true;
                        self.sidebar_open = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(self.export_picker.is_none(), |ui| {
                            ui.menu_button("Export", |ui| {
                                if ui.button("PNG image").clicked() {
                                    self.export(frame, ui.ctx(), ExportFormat::Png);
                                    ui.close();
                                }
                                if ui.button("SVG image").clicked() {
                                    self.export(frame, ui.ctx(), ExportFormat::Svg);
                                    ui.close();
                                }
                            });
                        });
                        if ui
                            .add_enabled(
                                self.image_picker.is_none(),
                                egui::Button::new(RichText::new("Add image").color(if dark {
                                    chrome.canvas
                                } else {
                                    Color32::WHITE
                                }))
                                .fill(accent)
                                .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            self.pick_image(frame, ui.ctx());
                        }
                        if ui
                            .button("Save board")
                            .on_hover_text("Save board · ⌘S")
                            .clicked()
                        {
                            self.save();
                        }
                        ui.add_space(7.0);
                        ui.add_enabled_ui(!self.future.is_empty(), |ui| {
                            if crate::theme_button::icon(
                                ui,
                                "redo-2",
                                "Redo · ⇧⌘Z",
                                dark,
                                false,
                                accent,
                            )
                            .clicked()
                            {
                                self.redo();
                            }
                        });
                        ui.add_enabled_ui(!self.history.is_empty(), |ui| {
                            if crate::theme_button::icon(
                                ui,
                                "undo-2",
                                "Undo · ⌘Z",
                                dark,
                                false,
                                accent,
                            )
                            .clicked()
                            {
                                self.undo();
                            }
                        });
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(if self.save_failed {
                                "Save failed"
                            } else if self.last_edit.is_some() {
                                "Saving…"
                            } else {
                                "Saved on this device"
                            })
                            .size(11.0)
                            .color(chrome.muted),
                        );
                    });
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.add_sized(
                        [58.0, 34.0],
                        egui::Label::new(
                            RichText::new("TOOLS")
                                .size(10.0)
                                .strong()
                                .color(chrome.muted),
                        ),
                    );
                    for (tool, icon, label) in [
                        (Tool::Select, "mouse-pointer-2", "Select and move"),
                        (Tool::Hand, "hand", "Select objects or pan empty canvas"),
                    ] {
                        if crate::theme_button::icon(
                            ui,
                            icon,
                            label,
                            dark,
                            self.tool == tool,
                            accent,
                        )
                        .clicked()
                        {
                            self.tool = tool;
                        }
                    }
                    ui.separator();
                    self.ink_picker(ui, dark, accent);
                    if crate::theme_button::icon(
                        ui,
                        "eraser",
                        "Eraser",
                        dark,
                        self.tool == Tool::Eraser,
                        accent,
                    )
                    .clicked()
                    {
                        self.tool = Tool::Eraser;
                    }
                    ui.separator();
                    self.shape_picker(ui, dark, accent);
                    if crate::theme_button::icon(
                        ui,
                        "sticky-note",
                        "Sticky note",
                        dark,
                        self.tool == Tool::Note,
                        accent,
                    )
                    .clicked()
                    {
                        self.tool = Tool::Note;
                    }
                    ui.separator();
                    ui.add_sized(
                        [58.0, 34.0],
                        egui::Label::new(
                            RichText::new("COLOR")
                                .size(10.0)
                                .strong()
                                .color(chrome.muted),
                        ),
                    );
                    for (color, name) in [
                        ([33, 39, 47], "Charcoal"),
                        ([39, 111, 171], "Blue"),
                        ([198, 69, 63], "Red"),
                        ([46, 130, 91], "Green"),
                        ([224, 157, 48], "Amber"),
                        ([139, 85, 173], "Purple"),
                    ] {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(30.0, 34.0), Sense::click());
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                ui.is_enabled(),
                                format!("{name} drawing color"),
                            )
                        });
                        ui.painter().circle_filled(rect.center(), 9.0, rgb(color));
                        if color == self.color || response.has_focus() {
                            ui.painter().circle_stroke(
                                rect.center(),
                                13.0,
                                Stroke::new(if response.has_focus() { 2.0 } else { 1.5 }, accent),
                            );
                        }
                        if response.clicked() {
                            self.color = color;
                        }
                        response.on_hover_text(name);
                    }
                    ui.color_edit_button_srgb(&mut self.color)
                        .on_hover_text("Custom color");
                    ui.separator();
                    let size_label = ui.add_sized(
                        [44.0, 34.0],
                        egui::Label::new(
                            RichText::new("SIZE")
                                .size(10.0)
                                .strong()
                                .color(chrome.muted),
                        ),
                    );
                    ui.add_sized(
                        [95.0, 24.0],
                        egui::Slider::new(&mut self.width, 1.0..=20.0)
                            .show_value(false)
                            .clamping(egui::SliderClamping::Always),
                    )
                    .labelled_by(size_label.id);
                    ui.label(RichText::new(format!("{:.0} px", self.width)).size(11.0));
                    if let Tool::Shape(shape) = self.tool
                        && !shape.is_open()
                    {
                        ui.checkbox(&mut self.filled, "Fill");
                    }
                });
            });
        let gap = Rect::from_min_max(
            pos2(ui.max_rect().left(), header.response.rect.bottom()),
            pos2(ui.max_rect().right(), ui.available_rect_before_wrap().top()),
        );
        if gap.height() > 0.0 {
            ui.painter().rect_filled(gap, 0, chrome.surface);
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let content_height = ui.available_height().max(120.0).min(height);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.set_height(content_height);
            if self.sidebar_open && ui.available_width() > 460.0 {
                ui.allocate_ui_with_layout(
                    vec2(230.0, content_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(230.0);
                        egui::Frame::new()
                            .fill(if dark { chrome.surface } else { chrome.canvas })
                            .stroke(Stroke::new(1.0, chrome.line))
                            .inner_margin(egui::Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_width(206.0);
                                ui.set_height(content_height - 24.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("whiteboard-sidebar")
                                    .show(ui, |ui| self.sidebar(ui, dark));
                            });
                    },
                );
            }
            let size = vec2(ui.available_width().max(150.0), content_height);
            self.canvas(ui, size, dark);
        });
        if let Some(notice) = self.notice.clone() {
            egui::Area::new(egui::Id::new("whiteboard-notice"))
                .anchor(egui::Align2::RIGHT_BOTTOM, vec2(-20.0, -20.0))
                .show(ui.ctx(), |ui| {
                    egui::Frame::new()
                        .fill(chrome.surface)
                        .stroke(Stroke::new(1.0, chrome.line))
                        .corner_radius(8)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(notice);
                                if ui.small_button("Dismiss").clicked() {
                                    self.notice = None;
                                }
                            });
                        });
                });
        }
        if self.delete_pending {
            egui::Modal::new(egui::Id::new("whiteboard-delete-confirm"))
                .frame(crate::ui_kit::modal_frame(dark))
                .show(ui.ctx(), |ui| {
                    ui.set_width(350.0);
                    ui.heading(if self.data.boards.len() == 1 {
                        "Clear this board?"
                    } else {
                        "Delete this board?"
                    });
                    ui.label("This removes its drawings, notes and images.");
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.delete_pending = false;
                        }
                        if ui
                            .button(if self.data.boards.len() == 1 {
                                "Clear board"
                            } else {
                                "Delete board"
                            })
                            .clicked()
                        {
                            self.delete_pending = false;
                            self.delete_board();
                        }
                    });
                });
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, dark: bool) {
        let chrome = crate::ui_kit::chrome(dark);
        let accent = crate::Workspace::Whiteboard.accent(dark);
        let mobile = crate::mobile::enabled(ui.ctx());
        let full_width = if mobile { ui.available_width() } else { 204.0 };
        let half_width = if mobile {
            ((full_width - 6.0) / 2.0).max(48.0)
        } else {
            99.0
        };
        let control_height = if mobile { 48.0 } else { 29.0 };
        ui.spacing_mut().item_spacing.y = if mobile { 8.0 } else { 4.0 };
        if mobile {
            ui.label(RichText::new("Board name").strong());
            let name = &mut self.board_mut().title;
            if ui
                .add_sized([full_width, 48.0], egui::TextEdit::singleline(name))
                .changed()
            {
                *name = name.chars().take(80).collect();
                self.schedule_save(ui.ctx());
            }
        } else {
            ui.horizontal(|ui| {
                ui.set_width(206.0);
                ui.label(
                    RichText::new("BOARDS")
                        .size(10.0)
                        .strong()
                        .color(chrome.muted),
                );
                ui.add_space(5.0);
                ui.label(
                    RichText::new(self.data.boards.len().to_string())
                        .size(10.0)
                        .color(chrome.muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme_button::icon(ui, "plus", "New board", dark, false, accent)
                        .clicked()
                    {
                        self.new_board();
                    }
                    let actions = crate::theme_button::icon(
                        ui,
                        "ellipsis",
                        "Board actions",
                        dark,
                        false,
                        accent,
                    );
                    egui::Popup::menu(&actions).show(|ui| {
                        ui.set_min_width(158.0);
                        if ui.button("Rename board").clicked() {
                            self.renaming_board = true;
                            self.rename_focus_pending = true;
                            ui.close();
                        }
                        ui.separator();
                        if ui
                            .button(if self.data.boards.len() == 1 {
                                "Clear board…"
                            } else {
                                "Delete board…"
                            })
                            .clicked()
                        {
                            self.delete_pending = true;
                            ui.close();
                        }
                    });
                });
            });
            let board_ids: Vec<(u64, String)> = self
                .data
                .boards
                .iter()
                .map(|board| (board.id, board.title.clone()))
                .collect();
            egui::ScrollArea::vertical()
                .max_height(165.0)
                .id_salt("whiteboard-board-list")
                .show(ui, |ui| {
                    for (id, title) in board_ids {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(206.0, 36.0), Sense::click());
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                ui.is_enabled(),
                                format!("Open board {title}"),
                            )
                        });
                        let active = self.data.active == id;
                        let fill = if active {
                            chrome
                                .canvas
                                .lerp_to_gamma(accent, if dark { 0.25 } else { 0.13 })
                        } else if response.hovered() || response.has_focus() {
                            chrome.hover
                        } else {
                            Color32::TRANSPARENT
                        };
                        ui.painter().rect_filled(rect, 8, fill);
                        if active || response.has_focus() {
                            ui.painter().rect_stroke(
                                rect,
                                8,
                                Stroke::new(if response.has_focus() { 1.5 } else { 1.0 }, accent),
                                egui::StrokeKind::Inside,
                            );
                        }
                        crate::icons::paint(
                            ui,
                            Rect::from_center_size(
                                rect.left_center() + vec2(18.0, 0.0),
                                vec2(18.0, 18.0),
                            ),
                            "panels-top-left",
                            16.0,
                            if active { accent } else { chrome.muted },
                        );
                        let display = if title.chars().count() > 21 {
                            format!("{}…", title.chars().take(20).collect::<String>())
                        } else {
                            title.clone()
                        };
                        ui.painter().text(
                            rect.left_center() + vec2(34.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            display,
                            egui::FontId::proportional(12.0),
                            if active { chrome.ink } else { chrome.muted },
                        );
                        let response = response.on_hover_text(&title);
                        if response.double_clicked() {
                            self.select_board(id);
                            self.renaming_board = true;
                            self.rename_focus_pending = true;
                        } else if response.clicked() {
                            self.select_board(id);
                        }
                    }
                });
        }
        if self.renaming_board && !mobile {
            ui.add_space(7.0);
            ui.label(
                RichText::new("RENAME BOARD")
                    .size(10.0)
                    .strong()
                    .color(chrome.muted),
            );
            let focus_pending = std::mem::take(&mut self.rename_focus_pending);
            let name = &mut self.board_mut().title;
            let response = ui.add(egui::TextEdit::singleline(name).desired_width(204.0));
            if focus_pending {
                response.request_focus();
            }
            if response.changed() {
                *name = name.chars().take(80).collect();
                self.schedule_save(ui.ctx());
            }
            if (!focus_pending
                && response.has_focus()
                && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                || ui.small_button("Done").clicked()
            {
                if self.board().title.trim().is_empty() {
                    self.board_mut().title = "Untitled board".into();
                }
                self.renaming_board = false;
                self.save();
            }
        }
        ui.add_space(13.0);
        ui.separator();
        ui.add_space(7.0);
        if !self.selected_extra.is_empty() {
            ui.label(
                RichText::new("SELECTION")
                    .size(10.0)
                    .strong()
                    .color(chrome.muted),
            );
            ui.label(
                RichText::new(format!("{} objects", self.selected_extra.len() + 1))
                    .size(14.0)
                    .strong()
                    .color(chrome.ink),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new("Drag the selection to move it together.")
                    .size(11.0)
                    .color(chrome.muted),
            );
            ui.add_space(12.0);
            if ui
                .add_sized(
                    [full_width, control_height],
                    egui::Button::new("Duplicate selection"),
                )
                .clicked()
            {
                self.duplicate_selected();
            }
            if ui
                .add_sized(
                    [full_width, control_height],
                    egui::Button::new("Bring selection to front"),
                )
                .clicked()
            {
                self.bring_selected_to_front();
            }
            if ui
                .add_sized(
                    [full_width, control_height],
                    egui::Button::new("Delete selection"),
                )
                .clicked()
            {
                self.delete_selected();
            }
            return;
        }
        if let Some(object) = self.active_object() {
            let mut angle = (object.rotation.to_degrees() + 180.0).rem_euclid(360.0) - 180.0;
            let kind_name = match &object.kind {
                Kind::Ink { style, .. } => style.label(),
                Kind::Shape { shape, .. } => shape.label(),
                Kind::Note { .. } => "Sticky note",
                Kind::Image { .. } => "Image",
            };
            ui.horizontal(|ui| {
                ui.set_width(206.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("SELECTED OBJECT")
                            .size(10.0)
                            .strong()
                            .color(chrome.muted),
                    );
                    ui.label(
                        RichText::new(kind_name)
                            .size(14.0)
                            .strong()
                            .color(chrome.ink),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme_button::icon(
                        ui,
                        "trash-2",
                        "Delete selected object · ⌫",
                        dark,
                        false,
                        accent,
                    )
                    .clicked()
                    {
                        self.delete_selected();
                    }
                });
            });
            if self.active_object().is_none() {
                return;
            }
            ui.add_space(10.0);
            ui.label(
                RichText::new("POSITION")
                    .size(10.0)
                    .strong()
                    .color(chrome.muted),
            );
            if let Some(object) = self.active_object() {
                let mut x = object.position[0];
                let mut y = object.position[1];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.add_sized(
                        [half_width, control_height],
                        egui::DragValue::new(&mut x).speed(1.0).prefix("X  "),
                    );
                    ui.add_sized(
                        [half_width, control_height],
                        egui::DragValue::new(&mut y).speed(1.0).prefix("Y  "),
                    );
                });
                if [x, y] != object.position {
                    self.remember();
                    if let Some(object) = self.active_object_mut() {
                        object.position = [x, y];
                    }
                    self.save();
                }
            }
            let old_size = self.active_object().and_then(|object| match &object.kind {
                Kind::Shape { shape, .. } if shape.is_open() => None,
                Kind::Shape { size, .. } | Kind::Note { size, .. } | Kind::Image { size, .. } => {
                    Some(*size)
                }
                Kind::Ink { .. } => None,
            });
            if let Some(mut size) = old_size {
                ui.add_space(7.0);
                ui.label(
                    RichText::new("SIZE")
                        .size(10.0)
                        .strong()
                        .color(chrome.muted),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.add_sized(
                        [half_width, control_height],
                        egui::DragValue::new(&mut size[0])
                            .speed(1.0)
                            .range(8.0..=6000.0)
                            .prefix("W  "),
                    );
                    ui.add_sized(
                        [half_width, control_height],
                        egui::DragValue::new(&mut size[1])
                            .speed(1.0)
                            .range(8.0..=6000.0)
                            .prefix("H  "),
                    );
                });
                if Some(size) != old_size {
                    self.remember();
                    if let Some(object) = self.active_object_mut() {
                        match &mut object.kind {
                            Kind::Shape { size: current, .. }
                            | Kind::Note { size: current, .. }
                            | Kind::Image { size: current, .. } => *current = size,
                            Kind::Ink { .. } => {}
                        }
                    }
                    self.save();
                }
            }
            ui.add_space(10.0);
            let rotation_label = ui.label(
                RichText::new("ROTATION")
                    .size(10.0)
                    .strong()
                    .color(chrome.muted),
            );
            let old_angle = angle;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add_sized(
                    [122.0, 28.0],
                    egui::Slider::new(&mut angle, -180.0..=180.0).show_value(false),
                )
                .labelled_by(rotation_label.id);
                ui.add_sized(
                    [76.0, 28.0],
                    egui::DragValue::new(&mut angle)
                        .speed(1.0)
                        .range(-180.0..=180.0)
                        .suffix("°"),
                )
                .labelled_by(rotation_label.id);
            });
            if (angle - old_angle).abs() > f32::EPSILON {
                self.remember();
                if let Some(object) = self.active_object_mut() {
                    object.rotation = angle.to_radians();
                }
                self.save();
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if ui
                    .add_sized([99.0, 28.0], egui::Button::new("-90°"))
                    .on_hover_text("Rotate 90° left")
                    .clicked()
                {
                    self.rotate_selected(-90.0);
                }
                if ui
                    .add_sized([99.0, 28.0], egui::Button::new("+90°"))
                    .on_hover_text("Rotate 90° right")
                    .clicked()
                {
                    self.rotate_selected(90.0);
                }
            });
            if !matches!(
                self.active_object().map(|object| &object.kind),
                Some(Kind::Note { .. })
            ) {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("FLIP")
                        .size(10.0)
                        .strong()
                        .color(chrome.muted),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ui
                        .add_sized([99.0, 28.0], egui::Button::new("Horizontal"))
                        .on_hover_text("Flip left to right")
                        .clicked()
                    {
                        self.flip_selected(true);
                    }
                    if ui
                        .add_sized([99.0, 28.0], egui::Button::new("Vertical"))
                        .on_hover_text("Flip top to bottom")
                        .clicked()
                    {
                        self.flip_selected(false);
                    }
                });
            }
            if matches!(
                self.active_object().map(|object| &object.kind),
                Some(Kind::Ink { .. } | Kind::Shape { .. })
            ) {
                ui.add_space(10.0);
                ui.label(
                    RichText::new("APPEARANCE")
                        .size(10.0)
                        .strong()
                        .color(chrome.muted),
                );
                if ui
                    .add_sized(
                        [full_width, control_height],
                        egui::Button::new("Apply selected color"),
                    )
                    .on_hover_text("Use the color chosen in the toolbar")
                    .clicked()
                {
                    self.recolor_selected();
                }
                let old_filled = self.active_object().and_then(|object| match &object.kind {
                    Kind::Shape { shape, filled, .. } if !shape.is_open() => Some(*filled),
                    _ => None,
                });
                if let Some(mut filled) = old_filled {
                    ui.checkbox(&mut filled, "Fill shape");
                    if Some(filled) != old_filled {
                        self.remember();
                        if let Some(Object {
                            kind: Kind::Shape { filled: value, .. },
                            ..
                        }) = self.active_object_mut()
                        {
                            *value = filled;
                        }
                        self.save();
                    }
                }
            }
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(5.0);
            ui.label(
                RichText::new("ARRANGE")
                    .size(10.0)
                    .strong()
                    .color(chrome.muted),
            );
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if ui
                    .add_sized([half_width, control_height], egui::Button::new("Duplicate"))
                    .clicked()
                {
                    self.duplicate_selected();
                }
                if ui
                    .add_sized(
                        [half_width, control_height],
                        egui::Button::new("Bring front"),
                    )
                    .clicked()
                {
                    self.bring_selected_to_front();
                }
            });
            if matches!(
                self.active_object().map(|object| &object.kind),
                Some(Kind::Note { .. })
            ) {
                ui.add_space(12.0);
                ui.label(
                    RichText::new("NOTE TEXT")
                        .size(10.0)
                        .strong()
                        .color(chrome.muted),
                );
                let prior_text = self.active_object().and_then(|object| {
                    if let Kind::Note { text, .. } = &object.kind {
                        Some(text.clone())
                    } else {
                        None
                    }
                });
                let selected = self.selected;
                if let Some(Object {
                    kind: Kind::Note { text, .. },
                    ..
                }) = self.active_object_mut()
                {
                    let response = ui.add(
                        egui::TextEdit::multiline(text)
                            .desired_width(190.0)
                            .desired_rows(6),
                    );
                    if response.changed() {
                        if let Some(Object {
                            kind: Kind::Note { text, .. },
                            ..
                        }) = self.active_object_mut()
                        {
                            *text = text.chars().take(7_500).collect();
                        }
                        if self.note_editing != selected {
                            let mut prior = self.board().clone();
                            if let (Some(id), Some(old)) = (selected, prior_text)
                                && let Some(object) =
                                    prior.objects.iter_mut().find(|object| object.id == id)
                                && let Kind::Note { text, .. } = &mut object.kind
                            {
                                *text = old;
                            }
                            if self.history.len() == 12 {
                                self.history.remove(0);
                            }
                            self.history.push(prior);
                            self.future.clear();
                            self.note_editing = selected;
                        }
                        self.schedule_save(ui.ctx());
                    }
                    if response.lost_focus() {
                        self.note_editing = None;
                        self.save();
                    }
                }
            }
        } else {
            ui.label(
                RichText::new("INSPECTOR")
                    .size(10.0)
                    .strong()
                    .color(chrome.muted),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Select an object to edit it.")
                    .size(12.0)
                    .color(chrome.muted),
            );
            ui.label(
                RichText::new("Use the arrow tool, then click an item on the board.")
                    .size(11.0)
                    .color(chrome.muted),
            );
        }
    }

    fn bring_selected_to_front(&mut self) {
        let ids: HashSet<_> = self.selected_ids().into_iter().collect();
        if ids.is_empty() {
            return;
        }
        if self
            .board()
            .objects
            .iter()
            .rev()
            .take(ids.len())
            .all(|object| ids.contains(&object.id))
        {
            return;
        }
        self.remember();
        let objects = std::mem::take(&mut self.board_mut().objects);
        let (mut behind, selected): (Vec<_>, Vec<_>) = objects
            .into_iter()
            .partition(|object| !ids.contains(&object.id));
        behind.extend(selected);
        self.board_mut().objects = behind;
        self.save();
    }

    fn rotate_selected(&mut self, degrees: f32) {
        if self.active_object().is_some() {
            self.remember();
            if let Some(object) = self.active_object_mut() {
                object.rotation =
                    (object.rotation + degrees.to_radians()).rem_euclid(std::f32::consts::TAU);
            }
            self.save();
        }
    }
    fn flip_selected(&mut self, horizontal: bool) {
        if self.active_object().is_none() {
            return;
        }
        self.remember();
        if let Some(object) = self.active_object_mut() {
            if horizontal {
                object.flip_x = !object.flip_x;
            } else {
                object.flip_y = !object.flip_y;
            }
        }
        self.save();
    }
    fn recolor_selected(&mut self) {
        let color = self.color;
        if self.active_object().is_none() {
            return;
        }
        self.remember();
        if let Some(object) = self.active_object_mut() {
            match &mut object.kind {
                Kind::Ink { color: current, .. } | Kind::Shape { color: current, .. } => {
                    *current = color
                }
                Kind::Note { .. } | Kind::Image { .. } => {}
            }
        }
        self.save();
    }
    fn duplicate_selected(&mut self) {
        let ids: HashSet<_> = self.selected_ids().into_iter().collect();
        if ids.is_empty() {
            return;
        }
        let originals: Vec<_> = self
            .board()
            .objects
            .iter()
            .filter(|object| ids.contains(&object.id))
            .cloned()
            .collect();
        if self.board().objects.len() + originals.len() > MAX_OBJECTS {
            self.notice = Some("This board has reached its object limit.".into());
            return;
        }
        self.remember();
        let mut new_ids = Vec::with_capacity(originals.len());
        for mut object in originals {
            object.id = self.data.next_id;
            self.data.next_id = self.data.next_id.saturating_add(1);
            object.position[0] += 18.0;
            object.position[1] += 18.0;
            new_ids.push(object.id);
            self.board_mut().objects.push(object);
        }
        self.set_selection(new_ids);
        self.save();
    }
    fn delete_selected(&mut self) {
        let ids: HashSet<_> = self.selected_ids().into_iter().collect();
        if !ids.is_empty() {
            self.remember();
            self.board_mut()
                .objects
                .retain(|object| !ids.contains(&object.id));
            self.set_selection(Vec::new());
            self.transform = None;
            self.save();
        }
    }

    fn update_transform(&mut self, pointer: Vec2, snap_rotation: bool) {
        let Some(drag) = &self.transform else {
            return;
        };
        let result = match drag.handle {
            SelectionHandle::Rotate => {
                rotated_by_handle(&drag.initial, drag.start_pointer, pointer, snap_rotation)
            }
            SelectionHandle::Corner(corner) => {
                resized_by_handle(&drag.initial, corner, drag.local_bounds, pointer)
            }
        };
        if let Some(object) = self.active_object_mut()
            && object.id == result.id
        {
            *object = result;
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui, size: Vec2, dark: bool) {
        self.ensure_textures(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        ui.painter().rect_filled(
            Rect::from_min_max(
                pos2(rect.left(), rect.top() - 2.0),
                pos2(rect.right(), rect.top()),
            ),
            0,
            crate::ui_kit::chrome(dark).surface,
        );
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0, Color32::WHITE);
        let origin = rect.center() + self.pan;
        let grid = 40.0 * self.zoom;
        if grid >= 12.0 {
            let mut x = rect.left() + (origin.x - rect.left()).rem_euclid(grid);
            while x < rect.right() {
                let mut y = rect.top() + (origin.y - rect.top()).rem_euclid(grid);
                while y < rect.bottom() {
                    painter.circle_filled(pos2(x, y), 0.75, Color32::from_gray(230));
                    y += grid;
                }
                x += grid;
            }
        }
        for object in &self.board().objects {
            paint_object(
                &painter,
                object,
                origin,
                self.zoom,
                self.textures.get(&object.id),
            );
        }
        if let Some(draft) = &self.draft {
            paint_draft(
                &painter,
                draft,
                self.tool,
                self.color,
                self.width,
                self.filled,
                origin,
                self.zoom,
            );
        }
        if self.selected_extra.is_empty() {
            if let Some(object) = self.active_object() {
                paint_selection_handles(&painter, object, origin, self.zoom);
            }
        } else if let Some(bounds) = selection_bounds(self.board(), &self.selected_ids()) {
            let outline = Rect::from_min_max(
                origin + vec2(bounds[0], bounds[1]) * self.zoom,
                origin + vec2(bounds[2], bounds[3]) * self.zoom,
            )
            .expand(5.0);
            painter.rect_stroke(
                outline,
                2.0,
                Stroke::new(1.5, Color32::from_rgb(135, 82, 43)),
                egui::StrokeKind::Outside,
            );
        }
        if let Some(marquee) = &self.marquee {
            let box_rect = Rect::from_two_pos(
                origin + marquee.start * self.zoom,
                origin + marquee.end * self.zoom,
            );
            painter.rect_filled(
                box_rect,
                2.0,
                Color32::from_rgba_unmultiplied(135, 82, 43, 25),
            );
            painter.rect_stroke(
                box_rect,
                2.0,
                Stroke::new(1.3, Color32::from_rgb(135, 82, 43)),
                egui::StrokeKind::Inside,
            );
        }
        if self.board().objects.is_empty() && self.draft.is_none() && rect.width() > 360.0 {
            painter.text(
                rect.center() + vec2(0.0, -12.0),
                egui::Align2::CENTER_CENTER,
                "Start with a sketch",
                egui::FontId::proportional(19.0),
                Color32::from_gray(123),
            );
            painter.text(
                rect.center() + vec2(0.0, 17.0),
                egui::Align2::CENTER_CENTER,
                if crate::mobile::enabled(ui.ctx()) {
                    "Choose Pen, Shapes or a Note below"
                } else {
                    "Choose Pen, Shapes or a Sticky note above"
                },
                egui::FontId::proportional(12.0),
                Color32::from_gray(153),
            );
        }
        if response.hovered() {
            let (zoom_delta, scroll) = ui
                .ctx()
                .input(|input| (input.zoom_delta(), input.smooth_scroll_delta));
            if (zoom_delta - 1.0).abs() > 0.001 {
                if let Some(pointer) = response.hover_pos() {
                    let before = (pointer - origin) / self.zoom;
                    self.zoom = (self.zoom * zoom_delta).clamp(0.25, 4.0);
                    self.pan = pointer - rect.center() - before * self.zoom;
                }
            } else if scroll != Vec2::ZERO {
                self.pan += scroll;
            }
        }
        let screen_pointer = response.interact_pointer_pos();
        let pointer = screen_pointer.map(|pos| (pos - origin) / self.zoom);
        if response.drag_started_by(egui::PointerButton::Primary) {
            let press = ui
                .ctx()
                .input(|input| input.pointer.press_origin())
                .or(screen_pointer);
            if let Some(start_screen) = press {
                let point = (start_screen - origin) / self.zoom;
                match self.tool {
                    Tool::Ink(_) | Tool::Shape(_) => {
                        self.draft = Some(Draft {
                            start: [point.x, point.y],
                            points: vec![[point.x, point.y]],
                        });
                    }
                    Tool::Select | Tool::Hand => {
                        let handle = self
                            .selected_extra
                            .is_empty()
                            .then(|| {
                                self.active_object()
                                    .map(|object| selection_geometry(object, origin, self.zoom))
                                    .and_then(|geometry| {
                                        selection_handle_at(&geometry, start_screen)
                                            .map(|handle| (handle, geometry.local_bounds))
                                    })
                            })
                            .flatten();
                        if let Some((handle, local_bounds)) = handle {
                            if let Some(initial) = self.active_object().cloned() {
                                self.remember();
                                self.transform = Some(TransformDrag {
                                    initial,
                                    handle,
                                    start_pointer: point,
                                    local_bounds,
                                });
                            }
                        } else {
                            let hit = self
                                .board()
                                .objects
                                .iter()
                                .rev()
                                .find(|object| object.hit(point))
                                .map(|object| object.id);
                            if let Some(id) = hit {
                                if !self.selected_ids().contains(&id) {
                                    self.set_selection(vec![id]);
                                }
                                self.remember();
                                self.moving = true;
                            } else {
                                self.set_selection(Vec::new());
                                if self.tool == Tool::Select {
                                    self.marquee = Some(Marquee {
                                        start: point,
                                        end: point,
                                    });
                                }
                            }
                        }
                    }
                    Tool::Eraser => self.erase_at(point),
                    Tool::Note => {}
                }
            }
        }
        if response.dragged_by(egui::PointerButton::Middle) {
            self.pan += ui.ctx().input(|input| input.pointer.delta());
        } else if response.dragged_by(egui::PointerButton::Primary) {
            if self.transform.is_some() {
                if let Some(point) = pointer {
                    self.update_transform(point, ui.ctx().input(|input| input.modifiers.shift));
                }
            } else if self.moving {
                let delta = ui.ctx().input(|input| input.pointer.delta()) / self.zoom;
                let ids: HashSet<_> = self.selected_ids().into_iter().collect();
                for object in &mut self.board_mut().objects {
                    if !ids.contains(&object.id) {
                        continue;
                    }
                    object.position[0] += delta.x;
                    object.position[1] += delta.y;
                }
            } else if let Some(marquee) = &mut self.marquee {
                if let Some(point) = pointer {
                    marquee.end = point;
                }
            } else if self.tool == Tool::Hand {
                self.pan += ui.ctx().input(|input| input.pointer.delta());
            } else if let Some(point) = pointer {
                if let Some(draft) = &mut self.draft {
                    if matches!(self.tool, Tool::Ink(_)) {
                        let previous = draft.points.last().copied().unwrap_or(draft.start);
                        if (vec2(point.x - previous[0], point.y - previous[1])).length_sq() > 0.5
                            && draft.points.len() < MAX_POINTS
                        {
                            draft.points.push([point.x, point.y]);
                        }
                    } else {
                        let point = match self.tool {
                            Tool::Shape(shape)
                                if !shape.is_open()
                                    && ui.ctx().input(|input| input.modifiers.shift) =>
                            {
                                constrained_square(draft.start, [point.x, point.y])
                            }
                            Tool::Shape(ShapeKind::Line | ShapeKind::ArrowLine)
                                if ui.ctx().input(|input| input.modifiers.shift) =>
                            {
                                constrained_line(draft.start, [point.x, point.y])
                            }
                            _ => [point.x, point.y],
                        };
                        draft.points.truncate(1);
                        draft.points.push(point);
                    }
                } else if self.tool == Tool::Eraser {
                    self.erase_at(point);
                }
            }
        }
        if response.drag_stopped_by(egui::PointerButton::Primary) {
            self.finish_draft();
            if let Some(mut marquee) = self.marquee.take() {
                if let Some(point) = pointer {
                    marquee.end = point;
                }
                let ids = objects_in_marquee(self.board(), marquee.start, marquee.end);
                self.set_selection(ids);
            }
            let transformed = self.transform.take().is_some();
            if self.moving || transformed {
                self.moving = false;
                self.save();
            }
        }
        if response.clicked() {
            if let Some(point) = pointer {
                match self.tool {
                    Tool::Ink(style) => self.add_ink(vec![[point.x, point.y]], style),
                    Tool::Note => {
                        self.add_object(
                            [point.x, point.y],
                            Kind::Note {
                                text: String::new(),
                                size: [180.0, 110.0],
                            },
                        );
                        self.tool = Tool::Select;
                        self.sidebar_open = true;
                    }
                    Tool::Select | Tool::Hand => {
                        let on_handle = self.selected_extra.is_empty()
                            && screen_pointer.is_some_and(|pos| {
                                self.active_object().is_some_and(|object| {
                                    selection_handle_at(
                                        &selection_geometry(object, origin, self.zoom),
                                        pos,
                                    )
                                    .is_some()
                                })
                            });
                        if !on_handle {
                            let hit = self
                                .board()
                                .objects
                                .iter()
                                .rev()
                                .find(|object| object.hit(point))
                                .map(|object| object.id);
                            self.set_selection(hit.into_iter().collect());
                        }
                    }
                    Tool::Eraser => self.erase_at(point),
                    _ => {}
                }
            }
        }
        let hint = if !self.selected_extra.is_empty() {
            "Drag selection to move  ·  Delete to remove all selected objects"
        } else if self.selected.is_some() {
            "Drag object to move  ·  Drag corners to resize  ·  Drag round handle to rotate"
        } else if self.tool == Tool::Hand {
            "Click an object to select  ·  Drag empty canvas to pan"
        } else {
            "Drag empty canvas to select objects  ·  Scroll to pan"
        };
        painter.text(
            rect.left_bottom() + vec2(18.0, -17.0),
            egui::Align2::LEFT_BOTTOM,
            hint,
            egui::FontId::proportional(11.0),
            Color32::from_gray(105),
        );
        let chrome = crate::ui_kit::chrome(dark);
        let accent = crate::Workspace::Whiteboard.accent(dark);
        egui::Area::new(egui::Id::new("whiteboard-zoom-controls"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(rect.right() - 176.0, rect.bottom() - 54.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(chrome.surface)
                    .stroke(Stroke::new(1.0, chrome.line))
                    .corner_radius(9)
                    .inner_margin(egui::Margin::symmetric(5, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            if crate::theme_button::icon(
                                ui, "minus", "Zoom out", dark, false, accent,
                            )
                            .clicked()
                            {
                                let before = self.zoom;
                                self.zoom = (self.zoom / 1.25).clamp(0.25, 4.0);
                                self.pan *= self.zoom / before;
                            }
                            ui.label(
                                RichText::new(format!("{:.0}%", self.zoom * 100.0))
                                    .size(11.0)
                                    .strong()
                                    .color(chrome.ink),
                            );
                            if crate::theme_button::icon(ui, "plus", "Zoom in", dark, false, accent)
                                .clicked()
                            {
                                let before = self.zoom;
                                self.zoom = (self.zoom * 1.25).clamp(0.25, 4.0);
                                self.pan *= self.zoom / before;
                            }
                            if crate::theme_button::icon(
                                ui,
                                "scan",
                                "Reset view to 100%",
                                dark,
                                false,
                                accent,
                            )
                            .clicked()
                            {
                                self.zoom = 1.0;
                                self.pan = Vec2::ZERO;
                            }
                        });
                    });
            });
        let cursor = if matches!(self.tool, Tool::Select | Tool::Hand) {
            let handle = response.hover_pos().and_then(|pos| {
                self.selected_extra
                    .is_empty()
                    .then(|| {
                        self.active_object().and_then(|object| {
                            selection_handle_at(&selection_geometry(object, origin, self.zoom), pos)
                        })
                    })
                    .flatten()
            });
            match handle {
                Some(SelectionHandle::Corner(0 | 2)) => egui::CursorIcon::ResizeNwSe,
                Some(SelectionHandle::Corner(_)) => egui::CursorIcon::ResizeNeSw,
                Some(SelectionHandle::Rotate) => egui::CursorIcon::Grab,
                None if self.moving || self.transform.is_some() => egui::CursorIcon::Grabbing,
                None if self.marquee.is_some() => egui::CursorIcon::Crosshair,
                None if response.hover_pos().is_some_and(|pos| {
                    self.board()
                        .objects
                        .iter()
                        .rev()
                        .any(|object| object.hit((pos - origin) / self.zoom))
                }) =>
                {
                    egui::CursorIcon::Grab
                }
                None if self.tool == Tool::Hand => egui::CursorIcon::AllScroll,
                None => egui::CursorIcon::Default,
            }
        } else {
            egui::CursorIcon::Crosshair
        };
        response.on_hover_cursor(cursor);
        if !ui.ctx().egui_wants_keyboard_input()
            && ui.ctx().input(|input| {
                input.key_pressed(egui::Key::Delete) || input.key_pressed(egui::Key::Backspace)
            })
            && self.selected.is_some()
        {
            self.delete_selected();
        }
        if matches!(self.tool, Tool::Select | Tool::Hand)
            && self.selected.is_some()
            && !ui.ctx().egui_wants_keyboard_input()
        {
            let nudge = ui.ctx().input(|input| {
                if input.modifiers.command || input.modifiers.alt || input.modifiers.ctrl {
                    return Vec2::ZERO;
                }
                let step = if input.modifiers.shift { 10.0 } else { 1.0 };
                vec2(
                    (i32::from(input.key_pressed(egui::Key::ArrowRight))
                        - i32::from(input.key_pressed(egui::Key::ArrowLeft)))
                        as f32
                        * step,
                    (i32::from(input.key_pressed(egui::Key::ArrowDown))
                        - i32::from(input.key_pressed(egui::Key::ArrowUp)))
                        as f32
                        * step,
                )
            });
            if nudge != Vec2::ZERO {
                self.remember();
                let ids: HashSet<_> = self.selected_ids().into_iter().collect();
                for object in &mut self.board_mut().objects {
                    if !ids.contains(&object.id) {
                        continue;
                    }
                    object.position[0] += nudge.x;
                    object.position[1] += nudge.y;
                }
                self.save();
            }
        }
        if !ui.ctx().egui_wants_keyboard_input()
            && ui
                .ctx()
                .input(|input| input.modifiers.command && input.key_pressed(egui::Key::Z))
        {
            if ui.ctx().input(|input| input.modifiers.shift) {
                self.redo();
            } else {
                self.undo();
            }
        }
    }

    fn add_ink(&mut self, points: Vec<[f32; 2]>, style: InkStyle) {
        let first = points.first().copied().unwrap_or([0.0, 0.0]);
        let local = points
            .into_iter()
            .map(|p| [p[0] - first[0], p[1] - first[1]])
            .collect();
        let (width, opacity) = style.stroke(self.width);
        self.add_object(
            first,
            Kind::Ink {
                points: local,
                color: self.color,
                width,
                opacity,
                style,
            },
        );
    }
    fn finish_draft(&mut self) {
        let Some(draft) = self.draft.take() else {
            return;
        };
        let Some(end) = draft.points.last().copied() else {
            return;
        };
        match self.tool {
            Tool::Ink(style) => self.add_ink(draft.points, style),
            Tool::Shape(shape) => {
                let x = draft.start[0].min(end[0]);
                let y = draft.start[1].min(end[1]);
                let width = (draft.start[0] - end[0]).abs();
                let height = (draft.start[1] - end[1]).abs();
                if width + height < 2.0 {
                    return;
                }
                let (position, size) = if shape.is_open() {
                    (
                        draft.start,
                        [end[0] - draft.start[0], end[1] - draft.start[1]],
                    )
                } else {
                    ([x, y], [width, height])
                };
                self.add_object(
                    position,
                    Kind::Shape {
                        shape,
                        size,
                        color: self.color,
                        width: self.width,
                        filled: self.filled,
                    },
                );
            }
            _ => {}
        }
    }
    fn erase_at(&mut self, point: Vec2) {
        if let Some(index) = self
            .board()
            .objects
            .iter()
            .rposition(|object| object.hit_with_radius(point, 9.0 / self.zoom))
        {
            self.remember();
            self.board_mut().objects.remove(index);
            self.set_selection(Vec::new());
            self.save();
        }
    }

    fn svg(&self) -> String {
        let board = self.board();
        let (mut left, mut top, mut right, mut bottom) =
            (-640.0_f32, -360.0_f32, 640.0_f32, 360.0_f32);
        for object in &board.objects {
            let [x0, y0, x1, y1] = object.world_bounds();
            left = left.min(x0 - 40.0);
            top = top.min(y0 - 40.0);
            right = right.max(x1 + 40.0);
            bottom = bottom.max(y1 + 40.0);
        }
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{left} {top} {} {}\" width=\"{}\" height=\"{}\"><rect x=\"{left}\" y=\"{top}\" width=\"{}\" height=\"{}\" fill=\"white\"/>",
            right - left,
            bottom - top,
            right - left,
            bottom - top,
            right - left,
            bottom - top
        );
        for object in &board.objects {
            object.write_svg(&mut out);
        }
        out.push_str("</svg>");
        out
    }

    fn write_png(&self, path: &Path) -> Result<(), String> {
        let mut options = resvg::usvg::Options::default();
        options.fontdb_mut().load_system_fonts();
        let tree = resvg::usvg::Tree::from_str(&self.svg(), &options)
            .map_err(|error| error.to_string())?;
        let size = tree.size();
        let scale = (4096.0 / size.width().max(size.height())).min(1.0);
        let width = (size.width() * scale).round().max(1.0) as u32;
        let height = (size.height() * scale).round().max(1.0) as u32;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
            .ok_or_else(|| "Could not allocate PNG image".to_string())?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        pixmap.save_png(path).map_err(|error| error.to_string())
    }
}

fn rgb(color: [u8; 3]) -> Color32 {
    Color32::from_rgb(color[0], color[1], color[2])
}

fn rotate(point: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    vec2(point.x * cos - point.y * sin, point.x * sin + point.y * cos)
}

fn constrained_square(start: [f32; 2], end: [f32; 2]) -> [f32; 2] {
    let edge = (end[0] - start[0]).abs().max((end[1] - start[1]).abs());
    [
        start[0] + edge.copysign(end[0] - start[0]),
        start[1] + edge.copysign(end[1] - start[1]),
    ]
}

fn constrained_line(start: [f32; 2], end: [f32; 2]) -> [f32; 2] {
    let delta = vec2(end[0] - start[0], end[1] - start[1]);
    let snapped = (delta.y.atan2(delta.x) / std::f32::consts::FRAC_PI_4).round()
        * std::f32::consts::FRAC_PI_4;
    let length = delta.length();
    [
        start[0] + length * snapped.cos(),
        start[1] + length * snapped.sin(),
    ]
}

fn arrow_head(end: Vec2) -> [Vec2; 3] {
    let length = end.length();
    if length < 0.001 {
        return [end; 3];
    }
    let direction = end / length;
    let side = vec2(-direction.y, direction.x);
    let head = (length * 0.28).clamp(4.0, 18.0).min(length * 0.8);
    let base = end - direction * head;
    [base + side * head * 0.48, end, base - side * head * 0.48]
}

fn rounded_points(size: [f32; 2], radius: f32) -> Vec<Vec2> {
    let (w, h) = (size[0], size[1]);
    let r = radius.min(w / 2.0).min(h / 2.0);
    if r < 0.5 {
        return vec![vec2(0.0, 0.0), vec2(w, 0.0), vec2(w, h), vec2(0.0, h)];
    }
    let mut points = Vec::with_capacity(36);
    for (cx, cy, start) in [
        (w - r, r, -std::f32::consts::FRAC_PI_2),
        (w - r, h - r, 0.0),
        (r, h - r, std::f32::consts::FRAC_PI_2),
        (r, r, std::f32::consts::PI),
    ] {
        for step in 0..=8 {
            let angle = start + step as f32 * std::f32::consts::FRAC_PI_2 / 8.0;
            points.push(vec2(cx + r * angle.cos(), cy + r * angle.sin()));
        }
    }
    points
}

fn shape_points(shape: ShapeKind, size: [f32; 2]) -> Vec<Vec2> {
    let (w, h) = (size[0], size[1]);
    match shape {
        ShapeKind::Line | ShapeKind::ArrowLine => vec![Vec2::ZERO, vec2(w, h)],
        ShapeKind::Curve => {
            let end = vec2(w, h);
            let length = end.length();
            let bend = if length > 0.001 {
                vec2(-h, w) / length * length.min(300.0) * 0.32
            } else {
                Vec2::ZERO
            };
            let control = end * 0.5 + bend;
            (0..=32)
                .map(|step| {
                    let t = step as f32 / 32.0;
                    control * (2.0 * (1.0 - t) * t) + end * t * t
                })
                .collect()
        }
        ShapeKind::Rectangle => {
            vec![vec2(0.0, 0.0), vec2(w, 0.0), vec2(w, h), vec2(0.0, h)]
        }
        ShapeKind::Ellipse => (0..48)
            .map(|step| {
                let angle = step as f32 * std::f32::consts::TAU / 48.0;
                vec2(w / 2.0 * (1.0 + angle.cos()), h / 2.0 * (1.0 + angle.sin()))
            })
            .collect(),
        ShapeKind::RoundedRectangle => rounded_points(size, w.min(h).min(100.0) * 0.18),
        ShapeKind::Capsule => rounded_points(size, w.min(h) / 2.0),
        ShapeKind::Arrow => vec![
            vec2(0.0, h * 0.34),
            vec2(w * 0.59, h * 0.34),
            vec2(w * 0.59, 0.0),
            vec2(w, h * 0.5),
            vec2(w * 0.59, h),
            vec2(w * 0.59, h * 0.66),
            vec2(0.0, h * 0.66),
        ],
        ShapeKind::Triangle => vec![vec2(w / 2.0, 0.0), vec2(w, h), vec2(0.0, h)],
        ShapeKind::Pentagon => (0..5)
            .map(|step| {
                let angle =
                    -std::f32::consts::FRAC_PI_2 + step as f32 * std::f32::consts::TAU / 5.0;
                vec2(w / 2.0 * (1.0 + angle.cos()), h / 2.0 * (1.0 + angle.sin()))
            })
            .collect(),
        ShapeKind::Diamond => vec![
            vec2(w / 2.0, 0.0),
            vec2(w, h / 2.0),
            vec2(w / 2.0, h),
            vec2(0.0, h / 2.0),
        ],
        ShapeKind::Parallelogram => vec![
            vec2(w * 0.25, 0.0),
            vec2(w, 0.0),
            vec2(w * 0.75, h),
            vec2(0.0, h),
        ],
        ShapeKind::RightTriangle => vec![vec2(0.0, 0.0), vec2(w, h), vec2(0.0, h)],
        ShapeKind::Hexagon => vec![
            vec2(w * 0.25, 0.0),
            vec2(w * 0.75, 0.0),
            vec2(w, h * 0.5),
            vec2(w * 0.75, h),
            vec2(w * 0.25, h),
            vec2(0.0, h * 0.5),
        ],
        ShapeKind::Star => (0..10)
            .map(|step| {
                let angle =
                    -std::f32::consts::FRAC_PI_2 + step as f32 * std::f32::consts::TAU / 10.0;
                let radius = if step % 2 == 0 { 0.5 } else { 0.22 };
                vec2(
                    w * (0.5 + radius * angle.cos()),
                    h * (0.5 + radius * angle.sin()),
                )
            })
            .collect(),
        ShapeKind::Callout => vec![
            vec2(0.0, 0.0),
            vec2(w, 0.0),
            vec2(w, h * 0.76),
            vec2(w * 0.55, h * 0.76),
            vec2(w * 0.35, h),
            vec2(w * 0.35, h * 0.76),
            vec2(0.0, h * 0.76),
        ],
    }
}

fn shape_bounds(shape: ShapeKind, size: [f32; 2]) -> [f32; 4] {
    let mut points = shape_points(shape, size);
    if shape == ShapeKind::ArrowLine {
        points.extend(arrow_head(vec2(size[0], size[1])));
    }
    let mut bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for point in points {
        bounds[0] = bounds[0].min(point.x);
        bounds[1] = bounds[1].min(point.y);
        bounds[2] = bounds[2].max(point.x);
        bounds[3] = bounds[3].max(point.y);
    }
    bounds
}

impl Object {
    fn valid(&self) -> bool {
        self.position
            .iter()
            .all(|n| n.is_finite() && n.abs() < 1_000_000.0)
            && self.rotation.is_finite()
            && match &self.kind {
                Kind::Ink { points, width, .. } => {
                    points.len() <= MAX_POINTS
                        && width.is_finite()
                        && *width > 0.0
                        && points
                            .iter()
                            .all(|p| p.iter().all(|n| n.is_finite() && n.abs() < 1_000_000.0))
                }
                Kind::Shape {
                    shape, size, width, ..
                } => {
                    width.is_finite()
                        && *width > 0.0
                        && size.iter().all(|n| {
                            n.is_finite() && (shape.is_open() || *n >= 0.0) && n.abs() < 1_000_000.0
                        })
                }
                Kind::Note { text, size } => {
                    text.len() < 32_000
                        && size
                            .iter()
                            .all(|n| n.is_finite() && *n > 0.0 && *n < 1_000_000.0)
                }
                Kind::Image { data, mime, size } => {
                    data.len() < 7 * 1024 * 1024
                        && data.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'=')
                        })
                        && matches!(mime.as_str(), "image/png" | "image/jpeg" | "image/webp")
                        && size
                            .iter()
                            .all(|n| n.is_finite() && *n > 0.0 && *n < 6_000.0)
                }
            }
    }
    fn local_point(&self, point: Vec2) -> Vec2 {
        let pivot = self.pivot();
        let rotated = rotate(
            point - vec2(self.position[0], self.position[1]) - pivot,
            -self.rotation,
        );
        vec2(
            rotated.x * if self.flip_x { -1.0 } else { 1.0 },
            rotated.y * if self.flip_y { -1.0 } else { 1.0 },
        ) + pivot
    }
    fn hit(&self, point: Vec2) -> bool {
        self.hit_with_radius(point, 5.0)
    }
    fn hit_with_radius(&self, point: Vec2, radius: f32) -> bool {
        let point = self.local_point(point);
        match &self.kind {
            Kind::Ink { points, width, .. } => {
                points.windows(2).any(|pair| {
                    distance_segment(
                        point,
                        vec2(pair[0][0], pair[0][1]),
                        vec2(pair[1][0], pair[1][1]),
                    ) <= radius + width / 2.0
                }) || points
                    .first()
                    .is_some_and(|p| (point - vec2(p[0], p[1])).length() <= radius + width / 2.0)
            }
            Kind::Shape {
                shape, size, width, ..
            } if shape.is_open() => {
                let points = shape_points(*shape, *size);
                let close_to_path = points.windows(2).any(|segment| {
                    distance_segment(point, segment[0], segment[1]) <= radius + width / 2.0
                });
                if *shape == ShapeKind::ArrowLine {
                    let head = arrow_head(vec2(size[0], size[1]));
                    close_to_path
                        || head.windows(2).any(|segment| {
                            distance_segment(point, segment[0], segment[1]) <= radius + width / 2.0
                        })
                } else {
                    close_to_path
                }
            }
            Kind::Shape { size, .. } | Kind::Note { size, .. } | Kind::Image { size, .. } => {
                let (x0, x1) = (0.0_f32.min(size[0]), 0.0_f32.max(size[0]));
                let (y0, y1) = (0.0_f32.min(size[1]), 0.0_f32.max(size[1]));
                point.x >= x0 - radius
                    && point.y >= y0 - radius
                    && point.x <= x1 + radius
                    && point.y <= y1 + radius
            }
        }
    }
    fn local_bounds(&self) -> [f32; 4] {
        match &self.kind {
            Kind::Ink { points, .. } => {
                let mut b = [0.0_f32; 4];
                for point in points {
                    b[0] = b[0].min(point[0]);
                    b[1] = b[1].min(point[1]);
                    b[2] = b[2].max(point[0]);
                    b[3] = b[3].max(point[1]);
                }
                b
            }
            Kind::Shape { shape, size, .. } if shape.is_open() => shape_bounds(*shape, *size),
            Kind::Shape { size, .. } | Kind::Note { size, .. } | Kind::Image { size, .. } => [
                0.0_f32.min(size[0]),
                0.0_f32.min(size[1]),
                0.0_f32.max(size[0]),
                0.0_f32.max(size[1]),
            ],
        }
    }
    fn pivot(&self) -> Vec2 {
        let b = self.local_bounds();
        vec2((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0)
    }
    fn world_point(&self, local: Vec2) -> Vec2 {
        let pivot = self.pivot();
        let relative = local - pivot;
        let flipped = vec2(
            relative.x * if self.flip_x { -1.0 } else { 1.0 },
            relative.y * if self.flip_y { -1.0 } else { 1.0 },
        );
        vec2(self.position[0], self.position[1]) + pivot + rotate(flipped, self.rotation)
    }
    fn world_bounds(&self) -> [f32; 4] {
        let local = self.local_bounds();
        let corners = [
            vec2(local[0], local[1]),
            vec2(local[2], local[1]),
            vec2(local[2], local[3]),
            vec2(local[0], local[3]),
        ];
        let mut bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        for corner in corners {
            let p = self.world_point(corner);
            bounds[0] = bounds[0].min(p.x);
            bounds[1] = bounds[1].min(p.y);
            bounds[2] = bounds[2].max(p.x);
            bounds[3] = bounds[3].max(p.y);
        }
        bounds
    }
    fn write_svg(&self, out: &mut String) {
        let angle = self.rotation.to_degrees();
        let pivot = self.pivot();
        out.push_str(&format!(
            "<g transform=\"translate({} {}) rotate({angle}) scale({} {}) translate({} {})\">",
            self.position[0] + pivot.x,
            self.position[1] + pivot.y,
            if self.flip_x { -1 } else { 1 },
            if self.flip_y { -1 } else { 1 },
            -pivot.x,
            -pivot.y
        ));
        match &self.kind {
            Kind::Ink {
                points,
                color,
                width,
                opacity,
                style,
            } => {
                if let Some(first) = points.first() {
                    let color = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
                    if points.len() == 1 {
                        out.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{color}\" opacity=\"{}\"/>", first[0], first[1], width / 2.0, *opacity as f32 / 255.0));
                    } else {
                        let cap = if matches!(style, InkStyle::Marker | InkStyle::Highlighter) {
                            "square"
                        } else {
                            "round"
                        };
                        out.push_str(&format!("<polyline fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"round\" opacity=\"{}\" points=\"", *opacity as f32 / 255.0));
                        for p in points {
                            out.push_str(&format!("{},{} ", p[0], p[1]));
                        }
                        out.push_str("\"/>");
                    }
                }
            }
            Kind::Shape {
                shape,
                size,
                color,
                width,
                filled,
            } => {
                let color = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
                let fill = if *filled { color.as_str() } else { "none" };
                match shape {
                    ShapeKind::Line => out.push_str(&format!("<line x1=\"0\" y1=\"0\" x2=\"{}\" y2=\"{}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0], size[1])),
                    ShapeKind::Rectangle => out.push_str(&format!("<rect width=\"{}\" height=\"{}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0], size[1])),
                    ShapeKind::Ellipse => out.push_str(&format!("<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0]/2.0, size[1]/2.0, size[0]/2.0, size[1]/2.0)),
                    ShapeKind::RoundedRectangle | ShapeKind::Capsule => {
                        let radius = if *shape == ShapeKind::Capsule {
                            size[0].min(size[1]) / 2.0
                        } else {
                            size[0].min(size[1]).min(100.0) * 0.18
                        };
                        out.push_str(&format!("<rect width=\"{}\" height=\"{}\" rx=\"{radius}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\"/>", size[0], size[1]));
                    }
                    ShapeKind::ArrowLine => {
                        let head = arrow_head(vec2(size[0], size[1]));
                        out.push_str(&format!("<path d=\"M 0 0 L {} {} M {} {} L {} {} L {} {}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", size[0], size[1], head[0].x, head[0].y, head[1].x, head[1].y, head[2].x, head[2].y));
                    }
                    ShapeKind::Curve | ShapeKind::Arrow | ShapeKind::Triangle | ShapeKind::Pentagon | ShapeKind::Diamond | ShapeKind::Parallelogram | ShapeKind::RightTriangle | ShapeKind::Hexagon | ShapeKind::Star | ShapeKind::Callout => {
                        let points = shape_points(*shape, *size);
                        let points = points.iter().map(|point| format!("{},{}", point.x, point.y)).collect::<Vec<_>>().join(" ");
                        if shape.is_open() {
                            out.push_str(&format!("<polyline points=\"{points}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"));
                        } else {
                            out.push_str(&format!("<polygon points=\"{points}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linejoin=\"round\"/>"));
                        }
                    }
                }
            }
            Kind::Note { text, size } => {
                out.push_str(&format!("<rect width=\"{}\" height=\"{}\" rx=\"8\" fill=\"#fff3cc\" stroke=\"#dbc98a\"/>", size[0], size[1]));
                for (line, text) in text.lines().take(8).enumerate() {
                    out.push_str(&format!("<text x=\"12\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#263038\">{}</text>", 23 + line * 18, xml_escape(text)));
                }
            }
            Kind::Image { data, mime, size } => {
                out.push_str(&format!(
                    "<image width=\"{}\" height=\"{}\" href=\"data:{mime};base64,{data}\"/>",
                    size[0], size[1]
                ));
            }
        }
        out.push_str("</g>");
    }
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn distance_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let length = ab.length_sq();
    if length <= f32::EPSILON {
        return (point - a).length();
    }
    let t = ((point - a).dot(ab) / length).clamp(0.0, 1.0);
    (point - (a + ab * t)).length()
}

fn point_on(object: &Object, local: Vec2, origin: Pos2, zoom: f32, pivot: Vec2) -> Pos2 {
    let relative = local - pivot;
    let flipped = vec2(
        relative.x * if object.flip_x { -1.0 } else { 1.0 },
        relative.y * if object.flip_y { -1.0 } else { 1.0 },
    );
    origin
        + (vec2(object.position[0], object.position[1]) + pivot + rotate(flipped, object.rotation))
            * zoom
}

fn corner_of(bounds: [f32; 4], index: usize) -> Vec2 {
    match index {
        0 => vec2(bounds[0], bounds[1]),
        1 => vec2(bounds[2], bounds[1]),
        2 => vec2(bounds[2], bounds[3]),
        _ => vec2(bounds[0], bounds[3]),
    }
}

fn selection_geometry(object: &Object, origin: Pos2, zoom: f32) -> SelectionGeometry {
    let mut bounds = object.local_bounds();
    let minimum = 24.0 / zoom;
    for (low, high) in [(0, 2), (1, 3)] {
        if bounds[high] - bounds[low] < minimum {
            let middle = (bounds[low] + bounds[high]) / 2.0;
            bounds[low] = middle - minimum / 2.0;
            bounds[high] = middle + minimum / 2.0;
        }
    }
    let pivot = object.pivot();
    let corners =
        [0, 1, 2, 3].map(|index| point_on(object, corner_of(bounds, index), origin, zoom, pivot));
    let top_middle = corners[0] + (corners[1] - corners[0]) / 2.0;
    let center = point_on(object, pivot, origin, zoom, pivot);
    let outward = (top_middle - center).normalized();
    SelectionGeometry {
        local_bounds: bounds,
        corners,
        top_middle,
        rotate_handle: top_middle + outward * 28.0,
    }
}

fn selection_bounds(board: &Board, ids: &[u64]) -> Option<[f32; 4]> {
    let mut bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    let mut found = false;
    for object in &board.objects {
        if ids.contains(&object.id) {
            let b = object.world_bounds();
            bounds[0] = bounds[0].min(b[0]);
            bounds[1] = bounds[1].min(b[1]);
            bounds[2] = bounds[2].max(b[2]);
            bounds[3] = bounds[3].max(b[3]);
            found = true;
        }
    }
    found.then_some(bounds)
}

fn objects_in_marquee(board: &Board, start: Vec2, end: Vec2) -> Vec<u64> {
    let bounds = [
        start.x.min(end.x),
        start.y.min(end.y),
        start.x.max(end.x),
        start.y.max(end.y),
    ];
    board
        .objects
        .iter()
        .filter(|object| {
            let b = object.world_bounds();
            b[0] >= bounds[0] && b[1] >= bounds[1] && b[2] <= bounds[2] && b[3] <= bounds[3]
        })
        .map(|object| object.id)
        .collect()
}

fn selection_handle_at(geometry: &SelectionGeometry, pointer: Pos2) -> Option<SelectionHandle> {
    if geometry.rotate_handle.distance(pointer) <= 13.0 {
        return Some(SelectionHandle::Rotate);
    }
    geometry
        .corners
        .iter()
        .enumerate()
        .filter_map(|(index, corner)| {
            let distance = corner.distance(pointer);
            (distance <= 11.0).then_some((distance, SelectionHandle::Corner(index)))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, handle)| handle)
}

fn rotated_by_handle(initial: &Object, start: Vec2, pointer: Vec2, snap: bool) -> Object {
    let mut result = initial.clone();
    let center = initial.world_point(initial.pivot());
    let from = start - center;
    let to = pointer - center;
    if from.length_sq() < 1.0 || to.length_sq() < 1.0 {
        return result;
    }
    let delta = to.y.atan2(to.x) - from.y.atan2(from.x);
    let mut angle = initial.rotation + delta;
    if snap {
        let step = std::f32::consts::PI / 12.0;
        angle = (angle / step).round() * step;
    }
    result.rotation = angle.rem_euclid(std::f32::consts::TAU);
    result
}

fn resized_by_handle(initial: &Object, corner: usize, visual: [f32; 4], pointer: Vec2) -> Object {
    let model = initial.local_bounds();
    let span = vec2(model[2] - model[0], model[3] - model[1]);
    if span.x < 0.5 && span.y < 0.5 {
        return initial.clone();
    }
    let handle = corner_of(visual, corner);
    let opposite = corner_of(visual, (corner + 2) % 4);
    let local = initial.local_point(pointer);
    if !local.x.is_finite() || !local.y.is_finite() {
        return initial.clone();
    }
    let minimum = if matches!(&initial.kind, Kind::Shape { shape, .. } if !shape.is_open())
        || matches!(&initial.kind, Kind::Note { .. } | Kind::Image { .. })
    {
        8.0
    } else {
        2.0
    };
    let clamp_ratio = |ratio: f32, extent: f32| {
        if extent < 0.5 {
            ratio.clamp(0.1, 20.0)
        } else {
            ratio.clamp((minimum / extent).min(1.0), (6000.0 / extent).max(1.0))
        }
    };
    let sx = clamp_ratio((local.x - opposite.x) / (handle.x - opposite.x), span.x);
    let sy = clamp_ratio((local.y - opposite.y) / (handle.y - opposite.y), span.y);
    let delta = local - handle;
    let map = |point: Vec2| {
        let mut mapped = vec2(point.x * sx, point.y * sy);
        if span.x < 0.5 && span.y >= 0.5 {
            let t = if matches!(corner, 2 | 3) {
                (point.y - model[1]) / span.y
            } else {
                (model[3] - point.y) / span.y
            };
            mapped.x += delta.x * t;
        }
        if span.y < 0.5 && span.x >= 0.5 {
            let t = if matches!(corner, 1 | 2) {
                (point.x - model[0]) / span.x
            } else {
                (model[2] - point.x) / span.x
            };
            mapped.y += delta.y * t;
        }
        mapped
    };
    let opposite_model = corner_of(model, (corner + 2) % 4);
    let anchor = initial.world_point(opposite_model);
    let mut result = initial.clone();
    let mapped_anchor = match &mut result.kind {
        Kind::Shape { size, .. } | Kind::Note { size, .. } | Kind::Image { size, .. } => {
            let start = map(Vec2::ZERO);
            let end = map(vec2(size[0], size[1]));
            *size = [end.x - start.x, end.y - start.y];
            map(opposite_model) - start
        }
        Kind::Ink { points, .. } => {
            for point in points {
                let mapped = map(vec2(point[0], point[1]));
                *point = [mapped.x, mapped.y];
            }
            map(opposite_model)
        }
    };
    let pivot = result.pivot();
    let relative = mapped_anchor - pivot;
    let flipped = vec2(
        relative.x * if result.flip_x { -1.0 } else { 1.0 },
        relative.y * if result.flip_y { -1.0 } else { 1.0 },
    );
    let offset = pivot + rotate(flipped, result.rotation);
    result.position = [anchor.x - offset.x, anchor.y - offset.y];
    if result.valid() {
        result
    } else {
        initial.clone()
    }
}

fn paint_selection_handles(painter: &egui::Painter, object: &Object, origin: Pos2, zoom: f32) {
    let geometry = selection_geometry(object, origin, zoom);
    let accent = Color32::from_rgb(135, 82, 43);
    painter.add(Shape::closed_line(
        geometry.corners.to_vec(),
        Stroke::new(1.4, accent),
    ));
    painter.line_segment(
        [geometry.top_middle, geometry.rotate_handle],
        Stroke::new(1.4, accent),
    );
    for corner in geometry.corners {
        let rect = Rect::from_center_size(corner, vec2(9.0, 9.0));
        painter.rect_filled(rect, 2.0, Color32::WHITE);
        painter.rect_stroke(
            rect,
            2.0,
            Stroke::new(1.5, accent),
            egui::StrokeKind::Inside,
        );
    }
    painter.circle_filled(geometry.rotate_handle, 9.0, Color32::WHITE);
    painter.circle_stroke(geometry.rotate_handle, 9.0, Stroke::new(1.5, accent));
    painter.circle_filled(geometry.rotate_handle, 2.2, accent);
}

fn paint_object(
    painter: &egui::Painter,
    object: &Object,
    origin: Pos2,
    zoom: f32,
    texture: Option<&TextureHandle>,
) {
    let pivot = object.pivot();
    match &object.kind {
        Kind::Ink {
            points,
            color,
            width,
            opacity,
            style,
        } => {
            let color = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], *opacity);
            let positions: Vec<_> = points
                .iter()
                .map(|p| point_on(object, vec2(p[0], p[1]), origin, zoom, pivot))
                .collect();
            if positions.len() == 1 {
                painter.circle_filled(positions[0], width * zoom / 2.0, color);
            } else if positions.len() > 1 {
                let ends = [positions[0], positions[positions.len() - 1]];
                painter.add(Shape::line(positions, Stroke::new(width * zoom, color)));
                if *style == InkStyle::Brush {
                    for cap in ends {
                        painter.circle_filled(cap, width * zoom / 2.0, color);
                    }
                }
            }
        }
        Kind::Shape {
            shape,
            size,
            color,
            width,
            filled,
        } => {
            let color = rgb(*color);
            let stroke = Stroke::new(width * zoom, color);
            match shape {
                ShapeKind::Line => {
                    painter.line_segment(
                        [
                            point_on(object, Vec2::ZERO, origin, zoom, pivot),
                            point_on(object, vec2(size[0], size[1]), origin, zoom, pivot),
                        ],
                        stroke,
                    );
                }
                ShapeKind::ArrowLine => {
                    painter.line_segment(
                        [
                            point_on(object, Vec2::ZERO, origin, zoom, pivot),
                            point_on(object, vec2(size[0], size[1]), origin, zoom, pivot),
                        ],
                        stroke,
                    );
                    let head = arrow_head(vec2(size[0], size[1]));
                    painter.add(Shape::line(
                        head.into_iter()
                            .map(|point| point_on(object, point, origin, zoom, pivot))
                            .collect(),
                        stroke,
                    ));
                }
                ShapeKind::Curve => {
                    painter.add(Shape::line(
                        shape_points(*shape, *size)
                            .into_iter()
                            .map(|point| point_on(object, point, origin, zoom, pivot))
                            .collect(),
                        stroke,
                    ));
                }
                _ => {
                    let points: Vec<_> = shape_points(*shape, *size)
                        .into_iter()
                        .map(|p| point_on(object, p, origin, zoom, pivot))
                        .collect();
                    if *filled {
                        match *shape {
                            ShapeKind::Arrow | ShapeKind::Callout => {
                                let (w, h) = (size[0], size[1]);
                                let parts = if *shape == ShapeKind::Arrow {
                                    [
                                        vec![
                                            vec2(0.0, h * 0.34),
                                            vec2(w * 0.59, h * 0.34),
                                            vec2(w * 0.59, h * 0.66),
                                            vec2(0.0, h * 0.66),
                                        ],
                                        vec![
                                            vec2(w * 0.59, 0.0),
                                            vec2(w, h * 0.5),
                                            vec2(w * 0.59, h),
                                        ],
                                    ]
                                } else {
                                    [
                                        vec![
                                            vec2(0.0, 0.0),
                                            vec2(w, 0.0),
                                            vec2(w, h * 0.76),
                                            vec2(0.0, h * 0.76),
                                        ],
                                        vec![
                                            vec2(w * 0.35, h * 0.76),
                                            vec2(w * 0.55, h * 0.76),
                                            vec2(w * 0.35, h),
                                        ],
                                    ]
                                };
                                for local in parts {
                                    painter.add(Shape::convex_polygon(
                                        local
                                            .into_iter()
                                            .map(|p| point_on(object, p, origin, zoom, pivot))
                                            .collect(),
                                        color,
                                        Stroke::NONE,
                                    ));
                                }
                            }
                            ShapeKind::Star => {
                                let center = point_on(
                                    object,
                                    vec2(size[0] / 2.0, size[1] / 2.0),
                                    origin,
                                    zoom,
                                    pivot,
                                );
                                let mut mesh = egui::Mesh::default();
                                mesh.colored_vertex(center, color);
                                for point in &points {
                                    mesh.colored_vertex(*point, color);
                                }
                                for index in 0..points.len() {
                                    mesh.add_triangle(
                                        0,
                                        (index + 1) as u32,
                                        ((index + 1) % points.len() + 1) as u32,
                                    );
                                }
                                painter.add(Shape::mesh(mesh));
                                painter.add(Shape::closed_line(points, Stroke::new(zoom, color)));
                            }
                            _ => {
                                painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
                            }
                        }
                    } else {
                        painter.add(Shape::closed_line(points, stroke));
                    }
                }
            }
        }
        Kind::Note { text, size } => {
            let points = [
                vec2(0.0, 0.0),
                vec2(size[0], 0.0),
                vec2(size[0], size[1]),
                vec2(0.0, size[1]),
            ]
            .map(|p| point_on(object, p, origin, zoom, pivot));
            painter.add(Shape::convex_polygon(
                points.to_vec(),
                Color32::from_rgb(255, 243, 204),
                Stroke::NONE,
            ));
            painter.add(Shape::closed_line(
                points.to_vec(),
                Stroke::new(1.0, Color32::from_rgb(222, 201, 139)),
            ));
            let display = if text.is_empty() {
                "Write a note…"
            } else {
                text.as_str()
            };
            let display = display.lines().take(5).collect::<Vec<_>>().join("\n");
            let galley = painter.layout(
                display,
                egui::FontId::proportional(14.0 * zoom.min(2.0)),
                Color32::from_rgb(38, 48, 56),
                (size[0] - 24.0) * zoom,
            );
            let pos = point_on(object, vec2(12.0, 10.0), origin, zoom, pivot);
            painter.add(Shape::Text(
                egui::epaint::TextShape::new(pos, galley, Color32::from_rgb(38, 48, 56))
                    .with_angle(object.rotation),
            ));
        }
        Kind::Image { size, .. } => {
            if let Some(texture) = texture {
                let mut mesh = egui::Mesh::with_texture(texture.id());
                mesh.add_rect_with_uv(
                    Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1])),
                    Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                for vertex in &mut mesh.vertices {
                    vertex.pos = point_on(object, vertex.pos.to_vec2(), origin, zoom, pivot);
                }
                painter.add(Shape::mesh(mesh));
            }
        }
    }
}

fn paint_draft(
    painter: &egui::Painter,
    draft: &Draft,
    tool: Tool,
    color: [u8; 3],
    width: f32,
    filled: bool,
    origin: Pos2,
    zoom: f32,
) {
    let points: Vec<_> = draft
        .points
        .iter()
        .map(|p| origin + vec2(p[0], p[1]) * zoom)
        .collect();
    if let Tool::Ink(style) = tool {
        let (width, opacity) = style.stroke(width);
        let color = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], opacity);
        if points.len() > 1 {
            painter.add(Shape::line(points, Stroke::new(width * zoom, color)));
        }
    } else if let (Tool::Shape(shape), Some(end)) = (tool, draft.points.last()) {
        let object = Object {
            id: 0,
            position: if shape.is_open() {
                draft.start
            } else {
                [draft.start[0].min(end[0]), draft.start[1].min(end[1])]
            },
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            kind: Kind::Shape {
                shape,
                size: if shape.is_open() {
                    [end[0] - draft.start[0], end[1] - draft.start[1]]
                } else {
                    [
                        (draft.start[0] - end[0]).abs(),
                        (draft.start[1] - end[1]).abs(),
                    ]
                },
                color,
                width,
                filled,
            },
        };
        paint_object(painter, &object, origin, zoom, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::{Harness, kittest::Queryable};

    struct BoardFixture {
        board: Whiteboard,
        dark: bool,
    }

    impl eframe::App for BoardFixture {
        fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
            self.board.show(ui, frame, self.dark);
        }
    }

    #[test]
    fn boards_and_names_survive_reopening_the_local_file() {
        let directory = std::env::temp_dir().join(format!(
            "polymath-whiteboard-reopen-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = directory.join("whiteboards.json");
        let mut board = Whiteboard::default();
        board.board_mut().title = "Planning".into();
        board.add_object(
            [12.0, 18.0],
            Kind::Shape {
                shape: ShapeKind::Rectangle,
                size: [40.0, 30.0],
                color: [33, 39, 47],
                width: 2.0,
                filled: false,
            },
        );
        board.save_to_path(&path);
        assert!(!board.save_failed);
        board.new_board();
        board.board_mut().title = "Sketches".into();
        board.save_to_path(&path);

        let mut reopened = Whiteboard::default();
        reopened.load_from_path(&path);
        assert!(reopened.library_open);
        assert!(reopened.has_saved_boards);
        assert_eq!(reopened.data.boards.len(), 2);
        assert_eq!(reopened.board().title, "Sketches");
        reopened.open_board(reopened.data.boards[0].id);
        assert_eq!(reopened.board().title, "Planning");
        assert_eq!(reopened.board().objects.len(), 1);
        assert!(reopened.board().objects[0].valid());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn first_new_board_uses_the_empty_starting_canvas() {
        let mut board = Whiteboard::default();
        board.library_open = true;
        board.start_new_board();
        assert!(!board.library_open);
        assert_eq!(board.data.boards.len(), 1);
        assert!(board.renaming_board);
        assert_eq!(board.board().title, "Untitled board");
    }

    #[test]
    fn unreadable_saved_boards_are_never_replaced() {
        let path = std::env::temp_dir().join(format!(
            "polymath-whiteboard-invalid-{}",
            std::process::id()
        ));
        fs::write(&path, b"not a board file").unwrap();
        let mut board = Whiteboard::default();
        board.load_from_path(&path);
        assert!(board.save_blocked);
        board.save_to_path(&path);
        assert_eq!(fs::read(&path).unwrap(), b"not a board file");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn startup_library_opens_saved_board() {
        for dark in [false, true] {
            let mut harness = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .with_os(egui::os::OperatingSystem::Mac)
                .build_eframe(move |cc| {
                    egui_extras::install_image_loaders(&cc.egui_ctx);
                    let mut board = Whiteboard::default();
                    board.library_open = true;
                    board.has_saved_boards = true;
                    board.board_mut().title = "Project sketch".into();
                    BoardFixture { board, dark }
                });
            harness.run_steps(4);
            assert_eq!(harness.state().board.board().title, "Project sketch");
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "New board")
                    .is_some()
            );
            if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                    "target/native-qa/whiteboard-068/library-{}.png",
                    if dark { "dark" } else { "light" }
                ));
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                harness.render().unwrap().save(path).unwrap();
            }
            harness.get_by_role_and_label(Role::Button, "Open").focus();
            harness.run_steps(2);
            harness.key_press(egui::Key::Enter);
            harness.run_steps(3);
            assert!(!harness.state().board.library_open);
            if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                    "target/native-qa/whiteboard-068/editor-{}.png",
                    if dark { "dark" } else { "light" }
                ));
                harness.render().unwrap().save(path).unwrap();
            }
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Save board")
                    .is_some()
            );
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "All boards")
                    .is_some()
            );
        }
    }

    #[test]
    fn library_lists_every_saved_board() {
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_os(egui::os::OperatingSystem::Mac)
            .build_eframe(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                let mut board = Whiteboard::default();
                board.library_open = true;
                board.has_saved_boards = true;
                board.board_mut().title = "Planning".into();
                board.data.boards.push(Board {
                    id: 2,
                    title: "Sketches".into(),
                    objects: Vec::new(),
                });
                board.data.active = 2;
                BoardFixture { board, dark: false }
            });
        harness.run_steps(4);
        assert!(harness.query_by_label("Planning").is_some());
        assert!(harness.query_by_label("Sketches").is_some());
        assert_eq!(
            harness
                .query_all_by_role_and_label(Role::Button, "Open")
                .count(),
            2
        );
        if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target/native-qa/whiteboard-068/library-two-boards.png");
            harness.render().unwrap().save(path).unwrap();
        }
    }

    #[test]
    fn shape_picker_opens_and_selects_with_keyboard() {
        for dark in [false, true] {
            let mut harness = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .with_os(egui::os::OperatingSystem::Mac)
                .build_eframe(move |cc| {
                    egui_extras::install_image_loaders(&cc.egui_ctx);
                    BoardFixture {
                        board: Whiteboard::default(),
                        dark,
                    }
                });
            harness.run_steps(4);
            if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                    "target/native-qa/whiteboard-065/empty-{}.png",
                    if dark { "dark" } else { "light" }
                ));
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                harness.render().unwrap().save(path).unwrap();
            }
            harness
                .get_by_role_and_label(Role::Button, "Shapes")
                .focus();
            harness.run_steps(2);
            harness.key_press(egui::Key::Enter);
            harness.run_steps(3);
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Draw Arrow line")
                    .is_some()
            );
            if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                    "target/native-qa/shapes-064/shape-picker-{}.png",
                    if dark { "dark" } else { "light" }
                ));
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                harness.render().unwrap().save(path).unwrap();
            }
            harness
                .get_by_role_and_label(Role::Button, "Draw Arrow line")
                .focus();
            harness.run_steps(2);
            harness.key_press(egui::Key::Enter);
            harness.run_steps(3);
            assert!(harness.state().board.tool == Tool::Shape(ShapeKind::ArrowLine));
            {
                let board = &mut harness.state_mut().board;
                board.tool = Tool::Select;
                board.add_object(
                    [0.0, 0.0],
                    Kind::Shape {
                        shape: ShapeKind::Rectangle,
                        size: [40.0, 30.0],
                        color: [33, 39, 47],
                        width: 2.0,
                        filled: false,
                    },
                );
            }
            harness.run_steps(2);
            harness.key_press(egui::Key::ArrowRight);
            harness.run_steps(2);
            assert_eq!(
                harness.state().board.active_object().unwrap().position[0],
                1.0
            );
        }
    }

    #[test]
    fn selection_inspector_keeps_board_actions_and_arrange_controls_accessible() {
        for dark in [false, true] {
            let mut harness = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .with_os(egui::os::OperatingSystem::Mac)
                .build_eframe(move |cc| {
                    egui_extras::install_image_loaders(&cc.egui_ctx);
                    let mut board = Whiteboard::default();
                    board.tool = Tool::Select;
                    board.add_object(
                        [0.0, 0.0],
                        Kind::Shape {
                            shape: ShapeKind::Rectangle,
                            size: [140.0, 95.0],
                            color: [39, 111, 171],
                            width: 2.0,
                            filled: true,
                        },
                    );
                    BoardFixture { board, dark }
                });
            harness.run_steps(4);
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Board actions")
                    .is_some()
            );
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Duplicate")
                    .is_some()
            );
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, "Bring front")
                    .is_some()
            );
            if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                    "target/native-qa/whiteboard-065/selection-{}.png",
                    if dark { "dark" } else { "light" }
                ));
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                harness.render().unwrap().save(path).unwrap();
            }
            harness
                .get_by_role_and_label(Role::Button, "Duplicate")
                .focus();
            harness.run_steps(2);
            harness.key_press(egui::Key::Enter);
            harness.run_steps(3);
            assert_eq!(harness.state().board.board().objects.len(), 2);
        }
    }

    #[test]
    fn board_actions_open_inline_rename() {
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_os(egui::os::OperatingSystem::Mac)
            .build_eframe(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                BoardFixture {
                    board: Whiteboard::default(),
                    dark: false,
                }
            });
        harness.run_steps(4);
        harness
            .get_by_role_and_label(Role::Button, "Board actions")
            .focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::Button, "Rename board")
                .is_some()
        );
        harness
            .get_by_role_and_label(Role::Button, "Rename board")
            .focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        assert!(harness.state().board.renaming_board);
    }

    #[test]
    fn hand_selects_topmost_object_and_pans_only_on_empty_canvas() {
        for dark in [false, true] {
            let mut harness = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_theme(if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                })
                .with_os(egui::os::OperatingSystem::Mac)
                .build_eframe(move |cc| {
                    egui_extras::install_image_loaders(&cc.egui_ctx);
                    let mut board = Whiteboard::default();
                    for position in [[0.0, 0.0], [20.0, 20.0]] {
                        board.add_object(
                            position,
                            Kind::Shape {
                                shape: ShapeKind::Rectangle,
                                size: [100.0, 100.0],
                                color: [39, 111, 171],
                                width: 2.0,
                                filled: true,
                            },
                        );
                    }
                    board.selected = None;
                    board.tool = Tool::Hand;
                    BoardFixture { board, dark }
                });
            harness.run_steps(4);
            let point = pos2(660.0, 455.0);
            harness.hover_at(point);
            harness.drag_at(point);
            harness.drop_at(point);
            harness.run_steps(2);
            let top_id = harness.state().board.board().objects[1].id;
            assert_eq!(harness.state().board.selected, Some(top_id));
            if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                    "target/native-qa/whiteboard-066/selected-{}.png",
                    if dark { "dark" } else { "light" }
                ));
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                harness.render().unwrap().save(path).unwrap();
            }
            let knob = selection_geometry(
                harness.state().board.active_object().unwrap(),
                pos2(616.0, 410.0),
                1.0,
            )
            .rotate_handle;
            let rotated_to = pos2(756.0, 480.0);
            harness.hover_at(knob);
            harness.drag_at(knob);
            harness.run_steps(1);
            harness.hover_at(rotated_to);
            harness.run_steps(1);
            harness.drop_at(rotated_to);
            harness.run_steps(2);
            let angle = harness.state().board.active_object().unwrap().rotation;
            assert!((angle - std::f32::consts::FRAC_PI_2).abs() < 0.1);
            let before = harness.state().board.active_object().unwrap().position;
            harness.hover_at(point);
            harness.drag_at(point);
            harness.run_steps(1);
            harness.hover_at(point + vec2(12.0, 9.0));
            harness.run_steps(1);
            harness.hover_at(point + vec2(26.0, 18.0));
            harness.run_steps(1);
            harness.drop_at(point + vec2(26.0, 18.0));
            harness.run_steps(2);
            let after = harness.state().board.active_object().unwrap().position;
            assert!(after[0] > before[0] && after[1] > before[1]);
            let old_pan = harness.state().board.pan;
            let blank = pos2(390.0, 320.0);
            harness.hover_at(blank);
            harness.drag_at(blank);
            harness.run_steps(1);
            harness.hover_at(blank + vec2(30.0, 20.0));
            harness.run_steps(1);
            harness.drop_at(blank + vec2(30.0, 20.0));
            harness.run_steps(2);
            assert!(harness.state().board.pan.x > old_pan.x);
        }
    }

    #[test]
    fn select_drag_boxes_multiple_objects_and_moves_them_together() {
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_theme(egui::Theme::Light)
            .with_os(egui::os::OperatingSystem::Mac)
            .build_eframe(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                let mut board = Whiteboard::default();
                for x in [0.0, 130.0, 280.0] {
                    board.add_object(
                        [x, 0.0],
                        Kind::Shape {
                            shape: ShapeKind::Rectangle,
                            size: [60.0, 60.0],
                            color: [33, 39, 47],
                            width: 2.0,
                            filled: true,
                        },
                    );
                }
                board.set_selection(Vec::new());
                board.tool = Tool::Select;
                BoardFixture { board, dark: false }
            });
        harness.run_steps(4);
        let start = pos2(580.0, 380.0);
        let end = pos2(820.0, 490.0);
        harness.hover_at(start);
        harness.drag_at(start);
        harness.run_steps(1);
        harness.hover_at(end);
        harness.run_steps(1);
        harness.drop_at(end);
        harness.run_steps(2);
        assert_eq!(harness.state().board.selected_ids().len(), 2);
        if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target/native-qa/whiteboard-0610/group-selection.png");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            harness.render().unwrap().save(path).unwrap();
        }
        let before: Vec<_> = harness
            .state()
            .board
            .board()
            .objects
            .iter()
            .map(|object| object.position)
            .collect();
        let inside = pos2(640.0, 430.0);
        harness.hover_at(inside);
        harness.drag_at(inside);
        harness.run_steps(1);
        harness.hover_at(inside + vec2(24.0, 16.0));
        harness.run_steps(1);
        harness.drop_at(inside + vec2(24.0, 16.0));
        harness.run_steps(2);
        let after = &harness.state().board.board().objects;
        assert!(after[0].position[0] > before[0][0]);
        assert!(after[1].position[0] > before[1][0]);
        assert_eq!(after[2].position, before[2]);
        harness.state_mut().board.delete_selected();
        assert_eq!(harness.state().board.board().objects.len(), 1);
        harness.state_mut().board.undo();
        assert_eq!(harness.state().board.board().objects.len(), 3);
    }

    #[test]
    fn on_canvas_handles_rotate_and_resize_while_anchoring_the_opposite_corner() {
        let rectangle = Object {
            id: 1,
            position: [100.0, 50.0],
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            kind: Kind::Shape {
                shape: ShapeKind::Rectangle,
                size: [120.0, 80.0],
                color: [39, 111, 171],
                width: 2.0,
                filled: true,
            },
        };
        let geometry = selection_geometry(&rectangle, Pos2::ZERO, 1.0);
        assert_eq!(
            selection_handle_at(&geometry, geometry.rotate_handle),
            Some(SelectionHandle::Rotate)
        );
        assert_eq!(
            selection_handle_at(&geometry, geometry.corners[2]),
            Some(SelectionHandle::Corner(2))
        );
        let center = rectangle.world_point(rectangle.pivot());
        let start = geometry.rotate_handle.to_vec2();
        let rotated = rotated_by_handle(&rectangle, start, center + vec2(68.0, 0.0), false);
        assert!((rotated.rotation - std::f32::consts::FRAC_PI_2).abs() < 0.01);
        let anchor = rectangle.world_point(vec2(0.0, 0.0));
        let resized = resized_by_handle(&rectangle, 2, geometry.local_bounds, vec2(250.0, 150.0));
        assert!(resized.valid());
        assert!((resized.world_point(vec2(0.0, 0.0)) - anchor).length() < 0.01);
        assert!(matches!(resized.kind, Kind::Shape { size, .. } if size == [150.0, 100.0]));

        let line = Object {
            id: 2,
            position: [0.0, 0.0],
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            kind: Kind::Shape {
                shape: ShapeKind::Line,
                size: [100.0, 0.0],
                color: [0, 0, 0],
                width: 2.0,
                filled: false,
            },
        };
        let geometry = selection_geometry(&line, Pos2::ZERO, 1.0);
        let resized = resized_by_handle(&line, 2, geometry.local_bounds, vec2(140.0, 30.0));
        assert!(resized.valid());
        assert!((resized.world_point(Vec2::ZERO) - line.world_point(Vec2::ZERO)).length() < 0.01);
        assert!(
            matches!(resized.kind, Kind::Shape { size, .. } if size[0] > 100.0 && size[1] > 0.0)
        );
    }

    #[test]
    fn dragging_a_selected_corner_resizes_the_shape_in_hand_mode() {
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_theme(egui::Theme::Light)
            .with_os(egui::os::OperatingSystem::Mac)
            .build_eframe(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                let mut board = Whiteboard::default();
                board.add_object(
                    [0.0, 0.0],
                    Kind::Shape {
                        shape: ShapeKind::Rectangle,
                        size: [100.0, 100.0],
                        color: [39, 111, 171],
                        width: 2.0,
                        filled: true,
                    },
                );
                board.tool = Tool::Hand;
                BoardFixture { board, dark: false }
            });
        harness.run_steps(4);
        let corner = selection_geometry(
            harness.state().board.active_object().unwrap(),
            pos2(616.0, 410.0),
            1.0,
        )
        .corners[2];
        let target = corner + vec2(30.0, 20.0);
        harness.hover_at(corner);
        harness.drag_at(corner);
        harness.run_steps(1);
        harness.hover_at(target);
        harness.run_steps(1);
        harness.drop_at(target);
        harness.run_steps(2);
        assert!(matches!(
            &harness.state().board.active_object().unwrap().kind,
            Kind::Shape { size, .. } if size[0] > 100.0 && size[1] > 100.0
        ));
    }

    #[test]
    fn ink_styles_render_distinct_strokes_and_old_boards_default_to_pen() {
        let mut board = Whiteboard::default();
        let mut widths = Vec::new();
        for style in InkStyle::ALL {
            board.add_ink(vec![[0.0, 0.0], [80.0, 10.0]], style);
            let Some(Object {
                kind:
                    Kind::Ink {
                        width,
                        opacity,
                        style: saved,
                        ..
                    },
                ..
            }) = board.active_object()
            else {
                panic!("new stroke was not selected");
            };
            assert_eq!(*saved, style);
            widths.push((*width, *opacity));
        }
        assert!(widths[0].0 < widths[1].0);
        assert!(widths[2].0 > widths[1].0 && widths[2].1 < widths[1].1);
        assert!(widths[3].0 > widths[1].0);
        assert!(widths[4].0 > widths[2].0 && widths[4].1 < widths[2].1);
        let mut legacy = serde_json::to_value(board.active_object().unwrap()).unwrap();
        legacy["kind"].as_object_mut().unwrap().remove("style");
        let loaded: Object = serde_json::from_value(legacy).unwrap();
        assert!(matches!(
            loaded.kind,
            Kind::Ink {
                style: InkStyle::Pen,
                ..
            }
        ));
    }

    #[test]
    fn ink_picker_exposes_each_style_to_keyboard_navigation() {
        let mut harness = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_theme(egui::Theme::Light)
            .with_os(egui::os::OperatingSystem::Mac)
            .build_eframe(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                BoardFixture {
                    board: Whiteboard::default(),
                    dark: false,
                }
            });
        harness.run_steps(4);
        harness.get_by_role_and_label(Role::Button, "Pen").focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        for style in InkStyle::ALL {
            let label = format!("Use {}", style.label());
            assert!(
                harness
                    .query_by_role_and_label(Role::Button, &label)
                    .is_some()
            );
        }
        if std::env::var_os("POLYMATH_RENDER_WHITEBOARD_TESTS").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target/native-qa/whiteboard-066/ink-picker.png");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            harness.render().unwrap().save(path).unwrap();
        }
        harness
            .get_by_role_and_label(Role::Button, "Use Brush")
            .focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        assert!(harness.state().board.tool == Tool::Ink(InkStyle::Brush));
    }

    #[test]
    fn expanded_shapes_survive_save_and_export() {
        let mut board = Whiteboard::default();
        for (index, shape) in ShapeKind::ALL.into_iter().enumerate() {
            let saved = serde_json::to_string(&shape).unwrap();
            assert_eq!(serde_json::from_str::<ShapeKind>(&saved).unwrap(), shape);
            board.add_object(
                [index as f32 % 4.0 * 120.0, index as f32 / 4.0 * 100.0],
                Kind::Shape {
                    shape,
                    size: [80.0, 60.0],
                    color: [39, 111, 171],
                    width: 2.0,
                    filled: !shape.is_open(),
                },
            );
        }
        assert!(serde_json::from_str::<ShapeKind>("\"rectangle\"").is_ok());
        let svg = board.svg();
        assert!(!svg.contains("NaN"));
        assert!(svg.contains("<polygon"));
        assert!(svg.contains("<polyline"));
        assert!(svg.contains("<path"));
        let path = std::env::temp_dir().join(format!(
            "polymath-shapes-{}-{}.png",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        board.write_png(&path).unwrap();
        let pixels = image::open(&path).unwrap().to_rgb8();
        assert!(pixels.pixels().any(|pixel| pixel.0 == [39, 111, 171]));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn curved_shapes_have_selectable_bounds_and_shift_constrains_size() {
        assert_eq!(constrained_square([10.0, 10.0], [30.0, 5.0]), [30.0, -10.0]);
        let angled = constrained_line([0.0, 0.0], [30.0, 4.0]);
        assert!((angled[1]).abs() < 0.001);
        assert!((angled[0] - (30.0_f32.hypot(4.0))).abs() < 0.001);
        for shape in [ShapeKind::Curve, ShapeKind::ArrowLine] {
            let object = Object {
                id: 1,
                position: [0.0, 0.0],
                rotation: 0.0,
                flip_x: false,
                flip_y: false,
                kind: Kind::Shape {
                    shape,
                    size: [100.0, -50.0],
                    color: [0, 0, 0],
                    width: 2.0,
                    filled: false,
                },
            };
            assert!(object.valid());
            let point = if shape == ShapeKind::Curve {
                shape_points(shape, [100.0, -50.0])[16]
            } else {
                arrow_head(vec2(100.0, -50.0))[0]
            };
            assert!(object.hit(point));
            let bounds = object.local_bounds();
            assert!(point.x >= bounds[0] && point.x <= bounds[2]);
            assert!(point.y >= bounds[1] && point.y <= bounds[3]);
        }
    }

    #[test]
    fn transform_round_trip_and_bounds_include_rotation() {
        let object = Object {
            id: 1,
            position: [100.0, 50.0],
            rotation: std::f32::consts::FRAC_PI_2,
            flip_x: true,
            flip_y: false,
            kind: Kind::Shape {
                shape: ShapeKind::Rectangle,
                size: [80.0, 40.0],
                color: [0, 0, 0],
                width: 2.0,
                filled: false,
            },
        };
        let local = vec2(12.0, 27.0);
        let world = object.world_point(local);
        assert!((object.local_point(world) - local).length() < 0.001);
        let bounds = object.world_bounds();
        assert!((bounds[2] - bounds[0] - 40.0).abs() < 0.001);
        assert!((bounds[3] - bounds[1] - 80.0).abs() < 0.001);
        assert!(object.hit(world));
    }

    #[test]
    fn svg_escapes_note_text_and_png_renders() {
        let mut whiteboard = Whiteboard::default();
        whiteboard.add_object(
            [720.0, 500.0],
            Kind::Note {
                text: "A & <B>".into(),
                size: [180.0, 110.0],
            },
        );
        let svg = whiteboard.svg();
        assert!(svg.contains("A &amp; &lt;B&gt;"));
        assert!(svg.contains("viewBox=\"-640 -360 1580 1010\""));
        let path = std::env::temp_dir().join(format!(
            "polymath-whiteboard-{}-{}.png",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        whiteboard.write_png(&path).unwrap();
        let image = image::open(&path).unwrap();
        assert_eq!(image.width(), 1580);
        assert_eq!(image.height(), 1010);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn loaded_image_data_cannot_inject_svg_attributes() {
        let object = Object {
            id: 1,
            position: [0.0, 0.0],
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            kind: Kind::Image {
                data: "abc\" onload=\"alert(1)".into(),
                mime: "image/png".into(),
                size: [100.0, 100.0],
            },
        };
        assert!(!object.valid());
    }
}
