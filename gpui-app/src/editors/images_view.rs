use super::images::ImagesEditor;
use crate::{
    components::{self, ButtonVariant, button},
    editors::input::TextInput,
    theme::{Palette, WorkspaceAccent, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

actions!(
    images,
    [
        ImageUndo,
        ImageRedo,
        ImageSave,
        ImageExport,
        ImageImport,
        ImageGrid,
        ImageDetail,
        ImageCrop,
        ImageMask,
        ImageFit,
        ImageRemove,
        ImageHistory,
        ImageCompare,
        ImageCompareSplit,
        ImageCompareTopBottom,
        ImageCompareSplitTopBottom,
        ImageOriginal,
        ImageMaskOverlay,
        ImageMaskOverlayMode,
        ImagePresets,
        ImageVersions,
        ImageCancelVersionRename,
        ImageCancelSmartAlbum,
        ImageCancelPreset,
        ImageInfo,
        ImageKeywords,
        ImageVisualizeSpots,
        ImageRefreshSpot,
        ImageDelete,
        ImageSelectAll,
        ImageSidebar
    ]
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum ImagePanel {
    Edit,
    Crop,
    Masking,
    Info,
    Versions,
    Presets,
    Keywords,
    Remove,
    RedEye,
    History,
}

pub struct ImagesView {
    editor: ImagesEditor,
    dark: bool,
    image: Option<Arc<RenderImage>>,
    rendering: bool,
    render_again: bool,
    preview_failed: bool,
    status: String,
    exporting: bool,
    export_dialog: Option<export_options::ExportDialog>,
    export_progress: Option<Arc<std::sync::Mutex<export_engine::ExportProgress>>>,
    saving: bool,
    save_cancel: Option<Arc<AtomicBool>>,
    export_cancel: Option<Arc<AtomicBool>>,
    write_generation: u64,
    importing: bool,
    import_dialog: Option<import_state::ImportDialog>,
    import_cancel: Option<Arc<AtomicBool>>,
    import_scan: Option<Arc<lightcraft_engine::import::ScanProgress>>,
    import_recovery: Option<String>,
    import_generation: u64,
    processing: bool,
    loading_catalog: bool,
    library_load_error: Option<String>,
    pending_open: VecDeque<std::path::PathBuf>,
    library: bool,
    left_open: bool,
    right: Option<ImagePanel>,
    expanded: BTreeSet<&'static str>,
    query: Entity<TextInput>,
    menu: Option<&'static str>,
    slider_bounds: BTreeMap<&'static str, std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>>,
    dragging: Option<lightcraft_engine::develop::ControlSpec>,
    thumbnails: BTreeMap<u64, Arc<RenderImage>>,
    thumbnail_pending: BTreeSet<u64>,
    thumbnail_failed: BTreeSet<u64>,
    zoom: f32,
    canvas_bounds: std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    histogram: Option<[Vec<u32>; 3]>,
    tool: Option<&'static str>,
    gesture: Vec<[f64; 2]>,
    organization: organization::OrganizationState,
    album_dialog: Option<album_dialog::AlbumDialog>,
    smart_dialog: Option<smart_state::SmartDialog>,
    about: Option<about::AboutState>,
    edit_text: Entity<TextInput>,
    focus: FocusHandle,
    numeric_edit: Option<(lightcraft_engine::develop::ControlSpec, Entity<TextInput>)>,
    filmstrip_scroll: ScrollHandle,
    profiles_open: bool,
    presets: presets_state::PresetsUi,
    variants: variants::Variants,
    versions: versions::VersionsUi,
    retouch: retouch::RetouchState,
    curve: curve::CurveState,
    compare: compare::CompareState,
    masking: masking::MaskingState,
    filmstrip_visible: bool,
    autosave: autosave::AutosaveState,
}
impl ImagesView {
    pub fn workspace(dark: bool, cx: &mut Context<Self>) -> Self {
        let mut view = Self::empty(dark, cx);
        view.importing = true;
        view.loading_catalog = true;
        let task = ImagesEditor::work(ImagesEditor::load_workspace);
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.importing = false;
                view.loading_catalog = false;
                match result {
                    Ok(editor) => {
                        view.editor = editor;
                        view.source_for_active();
                        if view.editor.session.active().is_some() {
                            view.refresh(cx);
                        }
                    }
                    Err(error) => {
                        view.status = error.clone();
                        if error.starts_with("Import recovery required:") {
                            view.import_recovery = Some(error.clone());
                            view.importing = true;
                        }
                        view.library_load_error = Some(error);
                    }
                }
                view.process_pending_open(cx);
                cx.notify();
            });
        })
        .detach();
        view.start_autosave(cx);
        view
    }
    pub fn empty(dark: bool, cx: &mut Context<Self>) -> Self {
        Self::new(ImagesEditor::empty(), dark, cx)
    }
    pub fn new(editor: ImagesEditor, dark: bool, cx: &mut Context<Self>) -> Self {
        let context = Some(
            "ImagesEditor && !PolymathTextInput && !ImagesExportDialog && !ImagesAlbumDialog && !ImagesVersionDialog && !ImagesPresetDialog && !ImagesSmartDialog && !ImagesAboutDialog && !ImagesImportDialog",
        );
        cx.bind_keys([
            KeyBinding::new("cmd-z", ImageUndo, context),
            KeyBinding::new("cmd-a", ImageSelectAll, context),
            KeyBinding::new("cmd-shift-l", ImageSidebar, context),
            KeyBinding::new("cmd-shift-z", ImageRedo, context),
            KeyBinding::new("cmd-s", ImageSave, context),
            KeyBinding::new("cmd-shift-e", ImageExport, context),
            KeyBinding::new("cmd-shift-i", ImageImport, context),
            KeyBinding::new("g", ImageGrid, context),
            KeyBinding::new("e", ImageDetail, context),
            KeyBinding::new("c", ImageCrop, context),
            KeyBinding::new("m", ImageMask, context),
            KeyBinding::new("o", ImageMaskOverlay, context),
            KeyBinding::new("shift-o", ImageMaskOverlayMode, context),
            KeyBinding::new("h", ImageRemove, context),
            KeyBinding::new("y", ImageCompare, context),
            KeyBinding::new("shift-y", ImageCompareSplit, context),
            KeyBinding::new("alt-y", ImageCompareTopBottom, context),
            KeyBinding::new("alt-shift-y", ImageCompareSplitTopBottom, context),
            KeyBinding::new("\\", ImageOriginal, context),
            KeyBinding::new("shift-p", ImagePresets, context),
            KeyBinding::new("shift-v", ImageVersions, context),
            KeyBinding::new(
                "escape",
                ImageCancelVersionRename,
                Some("ImagesVersionDialog"),
            ),
            KeyBinding::new("escape", ImageCancelSmartAlbum, Some("ImagesSmartDialog")),
            KeyBinding::new("escape", ImageCancelPreset, Some("ImagesPresetDialog")),
            KeyBinding::new("i", ImageInfo, context),
            KeyBinding::new("k", ImageKeywords, context),
            KeyBinding::new("a", ImageVisualizeSpots, context),
            KeyBinding::new("/", ImageRefreshSpot, context),
            KeyBinding::new("backspace", ImageDelete, context),
            KeyBinding::new("delete", ImageDelete, context),
            KeyBinding::new("space", ImageFit, context),
        ]);
        let library = editor.session.active().is_none();
        let query = cx.new(|cx| TextInput::new("", dark, cx));
        query.update(cx, |input, cx| input.set_placeholder("Search Photos", cx));
        let edit_text = cx.new(|cx| TextInput::new("", dark, cx));
        cx.subscribe(&query, |_, _, _: &crate::editors::input::Changed, cx| {
            cx.notify()
        })
        .detach();
        let mut view = Self {
            editor,
            dark,
            image: None,
            rendering: false,
            render_again: false,
            preview_failed: false,
            status: String::new(),
            exporting: false,
            export_dialog: None,
            export_progress: None,
            saving: false,
            save_cancel: None,
            export_cancel: None,
            write_generation: 0,
            importing: false,
            import_dialog: None,
            import_cancel: None,
            import_scan: None,
            import_recovery: None,
            import_generation: 0,
            processing: false,
            loading_catalog: false,
            library_load_error: None,
            pending_open: VecDeque::new(),
            library,
            left_open: false,
            right: None,
            expanded: BTreeSet::from(["Light", "Color"]),
            query,
            menu: None,
            slider_bounds: BTreeMap::new(),
            dragging: None,
            thumbnails: BTreeMap::new(),
            thumbnail_pending: BTreeSet::new(),
            thumbnail_failed: BTreeSet::new(),
            zoom: 1.0,
            canvas_bounds: Default::default(),
            histogram: None,
            tool: None,
            gesture: Vec::new(),
            organization: Default::default(),
            album_dialog: None,
            smart_dialog: None,
            about: None,
            edit_text,
            focus: cx.focus_handle(),
            numeric_edit: None,
            filmstrip_scroll: ScrollHandle::new(),
            profiles_open: false,
            presets: Default::default(),
            variants: Default::default(),
            versions: Default::default(),
            retouch: Default::default(),
            curve: Default::default(),
            compare: Default::default(),
            masking: Default::default(),
            filmstrip_visible: true,
            autosave: Default::default(),
        };
        if view.editor.session.active().is_some() {
            view.refresh(cx);
        }
        view
    }
    pub fn dirty(&self) -> bool {
        self.saving
            || self.exporting
            || (self.importing && !self.loading_catalog)
            || self.processing
            || self.editor.dirty()
    }
    pub fn has_running_write(&self) -> bool {
        self.saving
            || self.export_cancel.is_some()
            || self.import_cancel.is_some()
            || self.autosave.pending
            || self.presets.job.is_some()
    }
    pub fn cancel_writes(&mut self, cx: &mut Context<Self>) {
        self.pause_autosave();
        self.write_generation = self.write_generation.wrapping_add(1);
        for cancel in self
            .save_cancel
            .iter()
            .chain(self.export_cancel.iter())
            .chain(self.import_cancel.iter())
            .chain(self.presets.job.iter())
        {
            cancel.store(true, Ordering::Relaxed);
        }
        cx.notify();
    }
    pub fn document_path(&self) -> Option<std::path::PathBuf> {
        self.editor.active_path().map(std::path::Path::to_owned)
    }
    pub fn set_dark(&mut self, dark: bool, cx: &mut Context<Self>) {
        if self.dark == dark {
            return;
        }
        self.dark = dark;
        if let Some(dialog) = &self.versions.rename {
            dialog
                .input
                .update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some(dialog) = &self.presets.dialog {
            dialog.name.update(cx, |input, cx| input.set_dark(dark, cx));
            dialog
                .group
                .update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some(dialog) = &self.album_dialog {
            dialog.name.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        if let Some(dialog) = &self.smart_dialog {
            dialog.name.update(cx, |input, cx| input.set_dark(dark, cx));
            for input in dialog.inputs.values().flatten() {
                input.update(cx, |input, cx| input.set_dark(dark, cx));
            }
        }
        if let Some(dialog) = &self.export_dialog {
            for input in dialog.fields.values() {
                input.update(cx, |input, cx| input.set_dark(dark, cx));
            }
        }
        if let Some(dialog) = &self.import_dialog {
            for input in dialog.fields.values() {
                input.update(cx, |input, cx| input.set_dark(dark, cx));
            }
        }
        self.query.update(cx, |query, cx| query.set_dark(dark, cx));
        self.edit_text
            .update(cx, |input, cx| input.set_dark(dark, cx));
        if let Some((_, input)) = &self.numeric_edit {
            input.update(cx, |input, cx| input.set_dark(dark, cx));
        }
        cx.notify();
    }
    fn command(&mut self, id: &str, params: Value, cx: &mut Context<Self>) {
        if self.importing || self.processing {
            return;
        }
        if let Some(command) = match id {
            "develop.auto" => Some("develop.auto"),
            "spot.add" => Some("spot.add"),
            "spot.findDust" => Some("spot.findDust"),
            "spot.refreshSource" => Some("spot.refreshSource"),
            "mask.sampleColor" => Some("mask.sampleColor"),
            _ => None,
        } {
            self.background_command(command, params, cx);
            return;
        }
        self.variants.hover = None;
        self.status = self.editor.command(id, params).err().unwrap_or_default();
        if !id.starts_with("library.") {
            self.thumbnails.clear();
            self.thumbnail_failed.clear();
        }
        self.refresh(cx);
        cx.notify();
    }
    fn save_adjustments(&mut self, cx: &mut Context<Self>) {
        self.save_adjustments_with_feedback(true, cx);
    }
    fn save_adjustments_with_feedback(&mut self, feedback: bool, cx: &mut Context<Self>) {
        if self.importing
            || self.processing
            || self.saving
            || (self.editor.session.active().is_none() && !self.editor.is_workspace())
        {
            return;
        }
        if let Some(error) = &self.library_load_error {
            self.status = format!(
                "The saved Images library could not be loaded; it has been preserved. {error}"
            );
            cx.notify();
            return;
        }
        self.saving = true;
        self.autosave.pending = false;
        let cancel = Arc::new(AtomicBool::new(false));
        self.save_cancel = Some(cancel.clone());
        let snapshot = self.editor.saved_snapshot();
        let save = snapshot.clone();
        let task = ImagesEditor::work(move || save.save_cancellable(&cancel));
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.saving = false;
                v.save_cancel = None;
                match result {
                    Ok(()) => {
                        v.editor.mark_saved(&snapshot);
                        if feedback || v.status.is_empty() {
                            v.status = "Adjustments saved locally".into();
                        }
                    }
                    Err(e) => v.status = e,
                }
                v.process_pending_open(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn export_png(&mut self, cx: &mut Context<Self>) {
        if self.exporting
            || self.processing
            || self.importing
            || self.editor.session.active().is_none()
        {
            return;
        }
        self.exporting = true;
        let generation = self.write_generation;
        let picker = cx.prompt_for_new_path(std::path::Path::new("."), Some("Edited image.png"));
        let catalog = self.editor.session.catalog.clone();
        let selection = self.editor.session.selection.clone();
        cx.spawn(async move |this, cx| {
            let path = match picker.await {
                Ok(Ok(Some(p))) => p,
                _ => {
                    let _ = this.update(cx, |v, cx| {
                        v.exporting = false;
                        cx.notify();
                    });
                    return;
                }
            };
            let cancel = match this.update(cx, |view, cx| {
                if view.write_generation != generation {
                    view.exporting = false;
                    cx.notify();
                    return None;
                }
                let cancel = Arc::new(AtomicBool::new(false));
                view.export_cancel = Some(cancel.clone());
                cx.notify();
                Some(cancel)
            }) {
                Ok(Some(cancel)) => cancel,
                _ => return,
            };
            let task = ImagesEditor::work(move || {
                super::images::write::check(&cancel)?;
                if !path
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case("png"))
                {
                    return Err("Choose a .png destination".to_owned());
                }
                let mut session = ImagesEditor::native_session();
                session.catalog = catalog;
                session.selection = selection;
                let id = session.active().ok_or("No selected image")?;
                let photo = session.catalog.photo(id).ok_or("No selected image")?;
                let (w, h) = (photo.width as usize, photo.height as usize);
                if w == 0 || h == 0 || w.saturating_mul(h) > 32_000_000 {
                    return Err("Export supports images up to 32 megapixels".to_owned());
                }
                let rendered = session.render_export(
                    id,
                    w,
                    h,
                    lightcraft_engine::pipeline::OutputSpace::Srgb,
                    lightcraft_engine::pipeline::OutputDepth::U8,
                )?;
                let pixels = rendered.image;
                super::images::write::check(&cancel)?;
                let image = image::RgbaImage::from_raw(
                    pixels.width as u32,
                    pixels.height as u32,
                    pixels.data.into_iter().flatten().collect(),
                )
                .ok_or("Invalid output dimensions")?;
                let mut encoded = std::io::Cursor::new(Vec::new());
                image
                    .write_to(&mut encoded, image::ImageFormat::Png)
                    .map_err(|e| e.to_string())?;
                super::images::write::copy(&path, &encoded.into_inner(), &cancel)?;
                Ok::<_, String>(path)
            });
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.exporting = false;
                v.export_cancel = None;
                v.status = match result {
                    Ok(path) => format!("Exported {}", path.display()),
                    Err(e) => e,
                };
                cx.notify();
            });
        })
        .detach();
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.rendering {
            self.render_again = true;
            return;
        }
        self.rendering = true;
        self.preview_failed = false;
        // A render-only snapshot keeps decoding off-thread and editing undo
        // owned by the original session. It never attaches to a disk library.
        let catalog = self.editor.session.catalog.clone();
        let selection = self.editor.session.selection.clone();
        let overlay = self.preview_overlay();
        let before = self.editor.session.before.clone();
        let hover = self.hovered_settings();
        let need_before = self.compare.effective() != compare::CompareMode::Off && hover.is_none();
        let task = ImagesEditor::work(move || {
            compare::render_preview_look(catalog, selection, before, need_before, overlay, hover)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                v.rendering = false;
                if !v.render_again {
                    match result {
                        Ok(preview) => {
                            v.image = Some(preview.after);
                            v.compare.before = preview.before;
                            v.histogram = Some(preview.histogram);
                        }
                        Err(e) => {
                            v.preview_failed = true;
                            v.status = e;
                        }
                    }
                }
                if std::mem::take(&mut v.render_again) {
                    v.refresh(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
impl Drop for ImagesView {
    fn drop(&mut self) {
        for cancel in self
            .save_cancel
            .iter()
            .chain(self.export_cancel.iter())
            .chain(self.import_cancel.iter())
            .chain(self.presets.job.iter())
        {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}
#[path = "images_chrome.rs"]
mod chrome;

#[path = "images_library.rs"]
mod library;

#[path = "images_controls.rs"]
mod controls;

#[path = "images_autosave.rs"]
mod autosave;
#[path = "images_commands.rs"]
mod commands;
#[path = "images_geometry.rs"]
mod geometry;
#[path = "images_overlays.rs"]
mod overlays;
#[path = "images_retouch.rs"]
mod retouch;
#[path = "images_tools.rs"]
mod tools;

#[path = "images_export_dialog.rs"]
mod export_dialog;
#[path = "images_export_engine.rs"]
mod export_engine;
#[path = "images_export_fields.rs"]
mod export_fields;
#[path = "images_export_job.rs"]
mod export_job;
#[path = "images_export_options.rs"]
mod export_options;

#[path = "images_album_dialog.rs"]
mod album_dialog;
#[path = "images_organization.rs"]
mod organization;
#[path = "images_sidebar.rs"]
mod sidebar;

#[path = "images_icons.rs"]
mod icons;

#[path = "images_curve.rs"]
mod curve;

#[path = "images_about.rs"]
mod about;
#[path = "images_credits.rs"]
mod credits;

#[path = "images_compare.rs"]
mod compare;

#[path = "images_mask_panel.rs"]
mod mask_panel;
#[path = "images_masking.rs"]
mod masking;

#[path = "images_mask_range.rs"]
mod mask_range;

#[path = "images_import_dialog.rs"]
mod import_dialog;
#[path = "images_import_fields.rs"]
mod import_fields;
#[path = "images_import_flow.rs"]
mod import_flow;
#[path = "images_import_grid.rs"]
mod import_grid;
#[path = "images_import_options.rs"]
mod import_options;
#[path = "images_import_state.rs"]
mod import_state;

#[path = "images_mask_canvas.rs"]
mod mask_canvas;
#[path = "images_mask_geometry.rs"]
mod mask_geometry;

#[path = "images_smart_dialog.rs"]
mod smart_dialog;
#[path = "images_smart_rows.rs"]
mod smart_rows;
#[path = "images_smart_rules.rs"]
mod smart_rules;
#[path = "images_smart_state.rs"]
mod smart_state;

#[path = "images_smart_calendar.rs"]
mod smart_calendar;
#[path = "images_smart_date.rs"]
mod smart_date;

#[path = "images_presets_state.rs"]
mod presets_state;

#[path = "images_presets_jobs.rs"]
mod presets_jobs;

#[path = "images_presets_panel.rs"]
mod presets_panel;

#[path = "images_presets_dialog.rs"]
mod presets_dialog;

#[path = "images_variants.rs"]
mod variants;

#[path = "images_versions.rs"]
mod versions;
