//! Explicit local HTML preview. The native child is hidden whenever egui owns an overlay.
use crate::html_presentation::HtmlPresentation;
use std::{path::Path, sync::Arc};

#[derive(Default)]
pub(crate) struct HtmlPreviewState {
    pub preview: bool,
    pub presenting: bool,
    pub slide: usize,
    pub error: Option<String>,
    pub document: Option<Arc<HtmlPresentation>>,
    pub activate_in_primary: bool,
}

impl HtmlPreviewState {
    pub fn open(&mut self, path: &str) {
        if !cfg!(target_os = "macos") {
            self.error =
                Some("HTML presentation preview is currently available in the Mac app.".to_owned());
            self.preview = true;
            return;
        }
        if self.document.is_none() {
            match HtmlPresentation::load(Path::new(path)) {
                Ok(document) => {
                    self.document = Some(Arc::new(document));
                    self.slide = 0;
                    self.error = None;
                }
                Err(error) => self.error = Some(error),
            }
        }
        self.preview = true;
    }

    pub fn slide_count(&self) -> usize {
        self.document.as_ref().map_or(0, |doc| doc.slide_count())
    }

    pub fn go(&mut self, slide: usize) {
        self.slide = slide.min(self.slide_count().saturating_sub(1));
    }

    pub fn end_show(&mut self) {
        self.presenting = false;
    }
}

#[derive(Clone)]
struct CanvasRequest {
    path: String,
    rect: egui::Rect,
}

fn request_id() -> egui::Id {
    egui::Id::new("html-presentation-canvas")
}

/// Call before rendering the host. No request means the child must be hidden.
pub(crate) fn begin_frame(ctx: &egui::Context) {
    let overlay_owned_keys =
        egui::Popup::is_any_open(ctx) || ctx.memory(|memory| memory.top_modal_layer().is_some());
    ctx.data_mut(|data| {
        data.remove::<CanvasRequest>(request_id());
        data.remove::<egui::Rect>(egui::Id::new("html-end-show-rect"));
        data.insert_temp(egui::Id::new("html-overlay-owned-keys"), overlay_owned_keys);
    });
}

pub(crate) fn controls(
    ui: &mut egui::Ui,
    state: &mut HtmlPreviewState,
    path: &str,
    secondary: bool,
) {
    if secondary {
        if ui
            .button("Preview HTML")
            .on_hover_text("Open this preview in the full reading area. Both file tabs stay open.")
            .clicked()
        {
            state.activate_in_primary = true;
        }
        return;
    }
    if !state.preview {
        if ui
            .button("Preview HTML")
            .on_hover_text("Preview in the full reading area. Imported scripts stay disabled.")
            .clicked()
        {
            state.open(path);
        }
        return;
    }
    if ui
        .button("Source")
        .on_hover_text("Return to the HTML source")
        .clicked()
    {
        state.preview = false;
        state.end_show();
    }
    ui.separator();
    let count = state.slide_count();
    if ui
        .add_enabled(state.slide > 0, egui::Button::new("Previous"))
        .on_hover_text("Previous slide · Left arrow")
        .clicked()
    {
        state.go(state.slide.saturating_sub(1));
    }
    ui.label(if count > 0 {
        format!("{} / {count}", state.slide + 1)
    } else {
        "— / —".to_owned()
    });
    if ui
        .add_enabled(state.slide + 1 < count, egui::Button::new("Next"))
        .on_hover_text("Next slide · Right arrow")
        .clicked()
    {
        state.go(state.slide + 1);
    }
    ui.separator();
    if state.presenting {
        let end_show = ui
            .button("End Show")
            .on_hover_text("Return to Reader · Escape");
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::new("html-end-show-rect"), end_show.rect);
        });
        if end_show.clicked() {
            state.end_show();
        }
    } else if ui
        .add_enabled(
            count > 0 && state.error.is_none(),
            egui::Button::new("Present"),
        )
        .on_hover_text("Present in this window · Escape returns to Reader")
        .clicked()
    {
        state.presenting = true;
    }
    if let Some(document) = &state.document
        && !document.warnings().is_empty()
    {
        let count = document.warnings().len();
        ui.menu_button(format!("Details · {count}"), |ui| {
            ui.set_min_width(240.0);
            ui.set_max_width(360.0);
            ui.label(egui::RichText::new("Preview details").strong());
            ui.label("Some content was skipped to keep this preview local and read-only.");
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(240.0)
                .show(ui, |ui| {
                    for warning in document.warnings() {
                        ui.add(egui::Label::new(warning).wrap());
                        ui.add_space(4.0);
                    }
                });
        })
        .response
        .on_hover_text("Review skipped scripts, unavailable assets, and preview limits");
    }
}

/// Geometry-only diagnostics exposed by the opt-in authenticated control bridge.
/// Helps distinguish native capture coordinates from a stopped host paint pass.
pub(crate) fn inspect_geometry(ctx: &egui::Context) -> serde_json::Value {
    let ui_pass = ctx.cumulative_pass_nr();
    let pixels_per_point = ctx.pixels_per_point();
    let end_show_rect =
        ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new("html-end-show-rect")));
    ctx.input(|input| {
        let viewport = input.viewport();
        serde_json::json!({
            "ui_pass": ui_pass,
            "occluded": viewport.occluded,
            "minimized": viewport.minimized,
            "inner_rect": viewport.inner_rect,
            "outer_rect": viewport.outer_rect,
            "pixels_per_point": pixels_per_point,
            "native_pixels_per_point": viewport.native_pixels_per_point,
            "pointer": input.pointer.latest_pos(),
            "end_show_rect": end_show_rect,
        })
    })
}

pub(crate) fn secondary_preview(ui: &mut egui::Ui, state: &mut HtmlPreviewState) {
    egui::Frame::new().inner_margin(18).show(ui, |ui| {
        ui.label(egui::RichText::new("HTML preview").strong());
        ui.add_space(6.0);
        ui.label("Open this preview in the full reading area. Both file tabs stay open.");
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("Open preview").clicked() {
                state.activate_in_primary = true;
            }
            if ui.button("View source").clicked() {
                state.preview = false;
                state.end_show();
            }
        });
    });
}

/// The host's post-render synchronization places WKWebView inside this exact rectangle.
pub(crate) fn canvas(ui: &mut egui::Ui, state: &mut HtmlPreviewState, path: &str, dark: bool) {
    let chrome = crate::ui_kit::chrome(dark);
    if !cfg!(target_os = "macos") {
        ui.label("HTML presentation preview is currently available in the Mac app.");
        return;
    }
    // Capture ownership at frame start too: dismissing a menu must not let the same
    // Escape fall through and end the presentation later in this frame.
    let overlay_owned_keys = ui.ctx().data(|data| {
        data.get_temp::<bool>(egui::Id::new("html-overlay-owned-keys"))
            .unwrap_or(false)
    }) || egui::Popup::is_any_open(ui.ctx())
        || ui.ctx().memory(|memory| memory.top_modal_layer().is_some());
    if !overlay_owned_keys && (state.presenting || !ui.ctx().egui_wants_keyboard_input()) {
        ui.input_mut(|input| {
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                state.end_show();
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::PageDown)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
            {
                state.go(state.slide + 1);
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::PageUp)
            {
                state.go(state.slide.saturating_sub(1));
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                state.go(0);
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                state.go(state.slide_count().saturating_sub(1));
            }
        });
    }
    if let Some(error) = state.error.clone() {
        egui::Frame::new().inner_margin(20).show(ui, |ui| {
            ui.label(egui::RichText::new("Preview unavailable").strong());
            ui.add_space(6.0);
            ui.label(error);
            ui.add_space(8.0);
            if ui.button("Retry preview").clicked() {
                state.document = None;
                state.open(path);
            }
            ui.label(
                egui::RichText::new("The source file has not been changed.").color(chrome.muted),
            );
        });
        return;
    }
    preview_canvas(ui, state, path, dark);
}

/// Generated results use a fixed stage outside any scrolling egui container.
/// Demo inputs retain their keys; this canvas installs no presentation shortcuts.
pub(crate) fn generated_canvas(ui: &mut egui::Ui, state: &HtmlPreviewState, key: &str, dark: bool) {
    if !cfg!(target_os = "macos") {
        ui.label("Visual preview is currently available in the Mac app. The generated code is available on every platform.");
        return;
    }
    if let Some(error) = &state.error {
        ui.label(egui::RichText::new("Preview unavailable").strong());
        ui.label(error);
        return;
    }
    preview_canvas(ui, state, key, dark);
}

fn preview_canvas(ui: &mut egui::Ui, state: &HtmlPreviewState, path: &str, dark: bool) {
    let chrome = crate::ui_kit::chrome(dark);
    let (rect, _) = ui.allocate_exact_size(
        ui.available_size().max(egui::vec2(1.0, 1.0)),
        egui::Sense::hover(),
    );
    let rect = rect.intersect(ui.clip_rect());
    ui.painter().rect_filled(rect, 0.0, chrome.canvas);
    if state.document.is_some() {
        ui.ctx().data_mut(|data| {
            data.insert_temp(
                request_id(),
                CanvasRequest {
                    path: path.to_owned(),
                    rect,
                },
            );
        });
    }
}

/// Convert egui points to native physical pixels, including app zoom and Retina scale.
fn physical_bounds(rect: egui::Rect, pixels_per_point: f32) -> Option<[f64; 4]> {
    if !rect.is_finite()
        || !pixels_per_point.is_finite()
        || pixels_per_point <= 0.0
        || rect.width() <= 0.0
        || rect.height() <= 0.0
    {
        return None;
    }
    let scale = f64::from(pixels_per_point);
    Some([
        f64::from(rect.min.x) * scale,
        f64::from(rect.min.y) * scale,
        f64::from(rect.width()) * scale,
        f64::from(rect.height()) * scale,
    ])
}

#[derive(Debug, PartialEq)]
enum ViewerEvent {
    Ready,
    Slide(usize),
    Escape,
    Error,
}

fn parse_event(body: &str, count: usize) -> Option<ViewerEvent> {
    if body.len() > 512 {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    match value.get("kind")?.as_str()? {
        "escape" => Some(ViewerEvent::Escape),
        "error" => Some(ViewerEvent::Error),
        "ready" | "slide" => {
            let total = usize::try_from(value.get("total")?.as_u64()?).ok()?;
            let index = usize::try_from(value.get("index")?.as_u64()?).ok()?;
            (total == count && index < count).then_some(
                if value.get("kind")?.as_str()? == "ready" {
                    ViewerEvent::Ready
                } else {
                    ViewerEvent::Slide(index)
                },
            )
        }
        _ => None,
    }
}

/// Native messages are model updates, independent of a WebView or paint pass.
#[cfg(any(target_os = "macos", test))]
struct ViewerProgress {
    events: std::sync::mpsc::Receiver<ViewerEvent>,
    ready: bool,
    sent_slide: Option<usize>,
}

#[cfg(any(target_os = "macos", test))]
impl ViewerProgress {
    fn poll(&mut self, state: &mut HtmlPreviewState) -> bool {
        let control_changed = self.sent_slide.is_some_and(|slide| slide != state.slide);
        let mut changed = false;
        while let Ok(event) = self.events.try_recv() {
            match event {
                ViewerEvent::Ready => {
                    self.ready = true;
                    self.sent_slide = None;
                }
                ViewerEvent::Slide(slide) if !control_changed => {
                    state.go(slide);
                    self.sent_slide = Some(state.slide);
                }
                ViewerEvent::Escape => state.end_show(),
                ViewerEvent::Error => {
                    state.error = Some("The HTML preview could not finish loading. Return to Source or retry the preview.".to_owned());
                    state.end_show();
                }
                ViewerEvent::Slide(_) => {}
            }
            changed = true;
        }
        changed
    }
}

#[derive(Default)]
pub(crate) struct HtmlViewer {
    #[cfg(target_os = "macos")]
    native: Option<NativeViewer>,
    presentation_active: bool,
    fullscreen_before: bool,
    fullscreen_seen: bool,
    focus_presentation: bool,
}

#[cfg(target_os = "macos")]
struct NativeViewer {
    view: wry::WebView,
    url: String,
    progress: ViewerProgress,
    visible: bool,
}

impl HtmlViewer {
    pub fn inspect(&self) -> serde_json::Value {
        #[cfg(target_os = "macos")]
        if let Some(native) = &self.native {
            return serde_json::json!({"ready":native.progress.ready,"visible":native.visible});
        }
        serde_json::json!({"ready":false,"visible":false})
    }
    pub fn hide(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(native) = &mut self.native
            && native.visible
        {
            let _ = native
                .view
                .evaluate_script("window.polymathPresentation?.pause()");
            let _ = native.view.set_visible(false);
            let _ = native.view.focus_parent();
            native.visible = false;
        }
    }

    fn fullscreen(&mut self, ctx: &egui::Context, state: Option<&mut HtmlPreviewState>) {
        let fullscreen = ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
        let mut requested = state
            .as_ref()
            .is_some_and(|state| state.preview && state.presenting);
        if self.presentation_active && self.fullscreen_seen && !fullscreen {
            requested = false;
            if let Some(state) = state {
                state.end_show();
            }
        }
        if requested && !self.presentation_active {
            self.fullscreen_before = fullscreen;
            self.fullscreen_seen = fullscreen;
            self.presentation_active = true;
            self.focus_presentation = true;
            if !fullscreen {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            }
            ctx.request_repaint();
        } else if !requested && self.presentation_active {
            self.presentation_active = false;
            self.focus_presentation = false;
            self.fullscreen_seen = false;
            // Restoring presentation state must never close or minimize the app.
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen_before));
            #[cfg(target_os = "macos")]
            if let Some(native) = &self.native {
                let _ = native.view.focus_parent();
            }
            ctx.request_repaint();
        } else if requested && fullscreen {
            if !self.fullscreen_seen {
                self.focus_presentation = true;
            }
            self.fullscreen_seen = true;
        }
    }

    /// Drain native messages in App::logic before control inspection. A focused
    /// child can occlude the egui surface, leaving only logic ticks running.
    pub fn poll(
        &mut self,
        ctx: &egui::Context,
        source: Option<&mut crate::source_view::SourceFile>,
    ) {
        self.poll_state(ctx, source.and_then(|source| source.html.as_mut()));
    }

    pub fn poll_state(&mut self, ctx: &egui::Context, state: Option<&mut HtmlPreviewState>) {
        let Some(state) = state else {
            self.fullscreen(ctx, None);
            self.hide();
            return;
        };
        #[cfg(target_os = "macos")]
        if let Some(native) = &mut self.native
            && state
                .document
                .as_ref()
                .is_some_and(|doc| doc.url() == native.url)
        {
            if native.progress.poll(state) {
                ctx.request_repaint();
            }
        }

        self.fullscreen(ctx, Some(&mut *state));
    }

    /// Call after all host overlays, including on the presentation render path.
    /// `allowed` must exclude inactive workspaces, split views and host overlays.
    pub fn sync(
        &mut self,
        ctx: &egui::Context,
        frame: &mut eframe::Frame,
        source: Option<&mut crate::source_view::SourceFile>,
        allowed: bool,
    ) {
        match source {
            Some(source) => {
                self.sync_state(ctx, frame, &source.path, source.html.as_mut(), allowed)
            }
            None => self.sync_state(ctx, frame, "", None, allowed),
        }
    }

    /// Share the one native child with a fixed, non-scrolling generated-result stage.
    /// The key identifies the canvas; the prepared document URL identifies its content.
    pub fn sync_state(
        &mut self,
        ctx: &egui::Context,
        frame: &mut eframe::Frame,
        key: &str,
        mut state: Option<&mut HtmlPreviewState>,
        allowed: bool,
    ) {
        self.poll_state(ctx, state.as_deref_mut());
        let Some(state) = state else {
            return;
        };
        let request = ctx.data(|data| data.get_temp::<CanvasRequest>(request_id()));
        let request = request.filter(|request| request.path == key);
        let overlay = egui::Popup::is_any_open(ctx)
            || ctx.memory(|memory| memory.top_modal_layer().is_some());
        if !allowed || overlay || !state.preview || state.error.is_some() || request.is_none() {
            self.hide();
            return;
        }
        let Some(request) = request else {
            return;
        };
        let Some(bounds) = physical_bounds(request.rect, ctx.pixels_per_point()) else {
            self.hide();
            return;
        };
        #[cfg(target_os = "macos")]
        {
            let Some(document) = state.document.as_ref() else {
                self.hide();
                return;
            };
            let Some(_) = frame.winit_window() else {
                // Headless UI tests deliberately have no native window.
                return;
            };
            if self
                .native
                .as_ref()
                .is_none_or(|native| native.url != document.url())
            {
                self.hide();
                self.native = None;
                match NativeViewer::new(frame, Arc::clone(document), bounds, ctx.clone()) {
                    Ok(native) => self.native = Some(native),
                    Err(error) => {
                        state.error = Some(error);
                        state.end_show();
                        self.fullscreen(ctx, Some(&mut *state));
                        ctx.request_repaint();
                        return;
                    }
                }
            }
            if let Some(native) = &mut self.native {
                if let Err(error) = native.view.set_bounds(native_bounds(bounds)) {
                    state.error = Some(format!("Could not resize the HTML preview: {error}"));
                    self.hide();
                    ctx.request_repaint();
                    return;
                }
                if !native.visible {
                    if let Err(error) = native.view.set_visible(true) {
                        state.error = Some(format!("Could not show the HTML preview: {error}"));
                        ctx.request_repaint();
                        return;
                    }
                    native.visible = true;
                }
                if self.focus_presentation && native.progress.ready {
                    let _ = native.view.focus();
                    let _ = native
                        .view
                        .evaluate_script("window.polymathPresentation?.focus()");
                    self.focus_presentation = false;
                }
                if native.progress.ready && native.progress.sent_slide != Some(state.slide) {
                    // Only an already-validated numeric index enters executable code.
                    let script = format!("window.polymathPresentation.go({})", state.slide);
                    if let Err(error) = native.view.evaluate_script(&script) {
                        state.error = Some(format!("Could not change slides: {error}"));
                        ctx.request_repaint();
                    } else {
                        native.progress.sent_slide = Some(state.slide);
                    }
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (frame, bounds);
    }
}

#[cfg(target_os = "macos")]
fn native_bounds(bounds: [f64; 4]) -> wry::Rect {
    wry::Rect {
        position: wry::dpi::PhysicalPosition::new(bounds[0], bounds[1]).into(),
        size: wry::dpi::PhysicalSize::new(bounds[2], bounds[3]).into(),
    }
}

#[cfg(target_os = "macos")]
impl NativeViewer {
    fn new(
        frame: &eframe::Frame,
        document: Arc<HtmlPresentation>,
        bounds: [f64; 4],
        ctx: egui::Context,
    ) -> Result<Self, String> {
        use std::{borrow::Cow, sync::mpsc};
        let url = document.url();
        let navigation_url = url.clone();
        let ipc_url = url.clone();
        let count = document.slide_count();
        let (send, events) = mpsc::sync_channel(32);
        let view = wry::WebViewBuilder::new()
            .with_bounds(native_bounds(bounds))
            .with_visible(false)
            .with_incognito(true)
            .with_autoplay(false)
            .with_back_forward_navigation_gestures(false)
            .with_hotkeys_zoom(false)
            .with_general_autofill_enabled(false)
            .with_devtools(false)
            .with_navigation_handler(move |target| target == navigation_url)
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_permission_handler(|_| wry::PermissionResponse::Deny)
            .with_download_started_handler(|_, _| false)
            .with_custom_protocol("polymath-slide".to_owned(), move |_, request| {
                let range = request
                    .headers()
                    .get(wry::http::header::RANGE)
                    .and_then(|value| value.to_str().ok());
                let response =
                    document.response(&request.uri().to_string(), request.method().as_str(), range);
                let mut builder = wry::http::Response::builder()
                    .status(response.status)
                    .header(wry::http::header::CONTENT_TYPE, response.mime);
                for (key, value) in response.headers {
                    builder = builder.header(key, value);
                }
                match builder.body(Cow::Owned(response.body)) {
                    Ok(response) => response,
                    Err(_) => {
                        let mut response = wry::http::Response::new(Cow::Borrowed(
                            &b"Preview response unavailable"[..],
                        ));
                        *response.status_mut() = wry::http::StatusCode::INTERNAL_SERVER_ERROR;
                        response
                    }
                }
            })
            .with_ipc_handler(move |request| {
                if request.uri().to_string() != ipc_url {
                    return;
                }
                if let Some(event) = parse_event(request.body(), count) {
                    let _ = send.try_send(event);
                    ctx.request_repaint();
                }
            })
            .with_url(&url)
            .build_as_child(frame)
            .map_err(|error| format!("Could not start the local HTML preview: {error}"))?;
        Ok(Self {
            view,
            url,
            progress: ViewerProgress {
                events,
                ready: false,
                sent_slide: None,
            },
            visible: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_presentation_waits_for_fullscreen_and_restores_without_closing() {
        let ctx = egui::Context::default();
        let mut viewer = HtmlViewer::default();
        let mut state = HtmlPreviewState {
            preview: true,
            presenting: true,
            ..Default::default()
        };
        let mut frame = |fullscreen: bool, state: &mut HtmlPreviewState| {
            let mut input = egui::RawInput::default();
            input
                .viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .fullscreen = Some(fullscreen);
            let mut output = ctx.run_ui(input, |ui| viewer.fullscreen(ui.ctx(), Some(&mut *state)));
            output.textures_delta.clear();
            output
        };
        let output = frame(false, &mut state);
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Fullscreen(true)))
        );
        frame(false, &mut state);
        assert!(state.presenting, "native fullscreen entry is asynchronous");
        frame(true, &mut state);
        let output = frame(false, &mut state);
        assert!(!state.presenting);
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .all(|command| !matches!(
                    command,
                    egui::ViewportCommand::Close | egui::ViewportCommand::Minimized(true)
                ))
        );
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Fullscreen(false)))
        );
        assert!(
            !viewer.focus_presentation,
            "ending a show clears any deferred native focus request"
        );
    }

    #[test]
    fn ending_html_show_preserves_a_preexisting_fullscreen_window() {
        let ctx = egui::Context::default();
        let mut viewer = HtmlViewer::default();
        let mut state = HtmlPreviewState {
            preview: true,
            presenting: true,
            ..Default::default()
        };
        let mut input = egui::RawInput::default();
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .fullscreen = Some(true);
        let mut output = ctx.run_ui(input.clone(), |ui| {
            viewer.fullscreen(ui.ctx(), Some(&mut state))
        });
        output.textures_delta.clear();
        assert!(
            viewer.focus_presentation,
            "presentation entry must focus the native document once ready"
        );
        state.end_show();
        let mut output = ctx.run_ui(input, |ui| viewer.fullscreen(ui.ctx(), Some(&mut state)));
        output.textures_delta.clear();
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::Fullscreen(true)))
        );
        assert!(!state.presenting);
    }

    #[test]
    fn html_native_messages_update_during_logic_without_paint() {
        let document = HtmlPresentation::from_generated(crate::utilities_design_preview::HtmlPreview {
            html: "<html><head><meta http-equiv=\"Content-Security-Policy\" content=\"script-src 'none'\"></head><body>Preview</body></html>".to_owned(),
            width: 320.0,
            height: 200.0,
        }).expect("generated fixture");
        let mut state = HtmlPreviewState {
            preview: true,
            presenting: true,
            document: Some(Arc::new(document)),
            ..Default::default()
        };
        let (send, events) = std::sync::mpsc::sync_channel(4);
        let mut progress = ViewerProgress {
            events,
            ready: false,
            sent_slide: None,
        };
        send.send(ViewerEvent::Ready).expect("ready event");
        send.send(ViewerEvent::Slide(0)).expect("slide event");
        send.send(ViewerEvent::Escape).expect("escape event");
        let ctx = egui::Context::default();
        let _ = ctx.run_logic(&egui::RawInput::default(), |_| {
            assert!(progress.poll(&mut state));
        });
        assert!(progress.ready);
        assert_eq!(progress.sent_slide, Some(0));
        assert!(state.preview, "Escape keeps the document preview open");
        assert!(
            !state.presenting,
            "Escape ends the show without a paint pass"
        );
        assert!(state.document.is_some());
        assert!(
            !progress.poll(&mut state),
            "events are consumed exactly once"
        );
    }

    #[test]
    fn html_child_bounds_respect_zoom_and_retina() {
        let rect = egui::Rect::from_min_size(egui::pos2(20.0, 40.0), egui::vec2(800.0, 450.0));
        assert_eq!(
            physical_bounds(rect, 2.5),
            Some([50.0, 100.0, 2000.0, 1125.0])
        );
        assert_eq!(physical_bounds(rect, f32::NAN), None);
        assert_eq!(physical_bounds(egui::Rect::NOTHING, 1.0), None);
    }

    #[test]
    fn html_viewer_events_require_bounded_valid_slide_coordinates() {
        assert_eq!(
            parse_event(r#"{"kind":"ready","index":0,"total":3}"#, 3),
            Some(ViewerEvent::Ready)
        );
        assert_eq!(
            parse_event(r#"{"kind":"slide","index":3,"total":3}"#, 3),
            None
        );
        assert_eq!(
            parse_event(r#"{"kind":"slide","index":1,"total":2}"#, 3),
            None
        );
        assert_eq!(
            parse_event(r#"{"kind":"escape"}"#, 3),
            Some(ViewerEvent::Escape)
        );
        assert_eq!(parse_event(&" ".repeat(513), 3), None);
        assert_eq!(parse_event(r#"{"kind":"close"}"#, 3), None);
    }
}
#[cfg(test)]
#[path = "html_presentation_ui_end_show_tests.rs"]
mod end_show_tests;
