use crate::{
    Polymath, Shot, Workspace,
    control::{self, Request},
    media_view,
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// Workspace selection belongs to the host, not an editor's strict command schema.
fn editor_params(params: &Value) -> Value {
    let mut forwarded = params.clone();
    if let Some(object) = forwarded.as_object_mut() {
        object.remove("workspace");
    }
    forwarded
}

#[cfg(test)]
mod routing_tests {
    use super::editor_params;
    use serde_json::json;

    #[test]
    fn editor_routing_preserves_command_payload_and_original_request() {
        let request = json!({
            "workspace": "Reader", "paths": ["/tmp/front.pdf", "/tmp/back.pdf"],
            "modifiers": {"shift": true}, "params": {"workspace": "document-value"}
        });
        let forwarded = editor_params(&request);
        assert!(forwarded.get("workspace").is_none());
        assert_eq!(forwarded["paths"], request["paths"]);
        assert_eq!(forwarded["modifiers"], request["modifiers"]);
        assert_eq!(forwarded["params"], request["params"]);
        assert_eq!(request["workspace"], "Reader");
        assert_eq!(
            editor_params(&json!({"id":"page.interleave"})),
            json!({"id":"page.interleave"})
        );
        assert_eq!(
            editor_params(&serde_json::Value::Null),
            serde_json::Value::Null
        );
    }
}

impl Polymath {
    pub(crate) fn poll_control(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        while let Some(req) = self
            .server
            .as_ref()
            .and_then(|s| s.requests.try_recv().ok())
        {
            self.dispatch(req, ctx, frame);
        }
        self.editor_pending
            .retain(|(rx, reply, started)| match rx.try_recv() {
                Ok(result) => {
                    // An editor can finish a control request during logic without
                    // native input. Draw the changed state and drain dialog results
                    // even after the final pending request has been removed.
                    ctx.request_repaint();
                    let _ = reply.send(result);
                    false
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    let _ = reply.send(control::error("Editor control closed"));
                    false
                }
                _ if started.elapsed() > Duration::from_secs(12) => {
                    let _ = reply.send(control::error(
                        "Editor did not finish; inspect state before retrying",
                    ));
                    false
                }
                _ => true,
            });
        if !self.editor_pending.is_empty() || !self.shots.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
    }
    fn dispatch(&mut self, req: Request, ctx: &egui::Context, frame: &eframe::Frame) {
        let p = &req.params;
        let result = match req.method.as_str() {
            "app.inspect" => control::ok(self.summary()),
            "app.performance" => control::ok(json!({
                "frames": ctx.cumulative_frame_nr(),
                "passes": ctx.cumulative_pass_nr(),
                "repaintCauses": ctx.repaint_causes().iter().map(ToString::to_string).collect::<Vec<_>>(),
            })),
            #[cfg(not(target_os = "android"))]
            method if method.starts_with("app.media_tools.") => {
                self.dispatch_media_tool(method, p, ctx)
            }
            #[cfg(not(target_os = "android"))]
            "app.image_tools.list" => control::ok(json!({"tools": crate::image_tools::tools()})),
            #[cfg(not(target_os = "android"))]
            "app.image_tools.configure" => match self.image_tools.configure(p.clone()) {
                Ok(()) => control::ok(self.image_tools.inspect()),
                Err(error) => control::error(&error),
            },
            #[cfg(not(target_os = "android"))]
            "app.image_tools.clear" => match self.image_tools.clear_queue() {
                Ok(()) => control::ok(self.image_tools.inspect()),
                Err(error) => control::error(&error),
            },
            #[cfg(not(target_os = "android"))]
            "app.image_tools.browse" => match self.image_tools.browse() {
                Ok(()) => {
                    self.activate(Workspace::Images, ctx);
                    self.image_tools_visible = true;
                    control::ok(self.image_tools.inspect())
                }
                Err(error) => control::error(&error),
            },
            #[cfg(not(target_os = "android"))]
            "app.image_tools.inspect" => control::ok(json!({
                "visible": self.active == Workspace::Images && self.image_tools_visible,
                "state": self.image_tools.inspect(),
            })),
            #[cfg(not(target_os = "android"))]
            "app.image_tools.open" => match p.get("id").and_then(Value::as_str) {
                Some(id) => match self.open_image_tool(id, ctx) {
                    Ok(()) => control::ok(self.image_tools.inspect()),
                    Err(error) => control::error(&error),
                },
                None => control::error("id must name an image tool"),
            },
            #[cfg(not(target_os = "android"))]
            "app.image_tools.add" => {
                let paths = p
                    .get("paths")
                    .and_then(Value::as_array)
                    .filter(|paths| !paths.is_empty() && paths.len() <= 64)
                    .and_then(|paths| {
                        paths
                            .iter()
                            .map(|path| path.as_str().map(std::path::PathBuf::from))
                            .collect::<Option<Vec<_>>>()
                    });
                match paths {
                    Some(paths) => match self.add_image_tool_paths(paths) {
                        Ok(()) => control::ok(self.image_tools.inspect()),
                        Err(error) => control::error(&error),
                    },
                    None => control::error("paths must contain between 1 and 64 file paths"),
                }
            }
            #[cfg(not(target_os = "android"))]
            "app.image_tools.preview" => match self.image_tools.start_preview(ctx) {
                Ok(()) => control::ok(self.image_tools.inspect()),
                Err(error) => control::error(&error),
            },
            #[cfg(not(target_os = "android"))]
            "app.image_tools.export" => match p.get("path").and_then(Value::as_str) {
                Some(path) if !path.is_empty() => {
                    match self.image_tools.start_export(path.into(), ctx) {
                        Ok(()) => control::ok(self.image_tools.inspect()),
                        Err(error) => control::error(&error),
                    }
                }
                _ => {
                    control::error("path must name a new output file or a batch destination folder")
                }
            },
            #[cfg(not(target_os = "android"))]
            "app.image_tools.cancel" => {
                self.image_tools.cancel();
                control::ok(self.image_tools.inspect())
            }
            "app.html.inspect" => control::ok(json!({
                "path": self.source.as_ref().map(|source| &source.path),
                "preview": self.source.as_ref().is_some_and(|source| source.html_previewing()),
                "presenting": self.source.as_ref().is_some_and(|source| source.html_presenting()),
                "slide": self.source.as_ref().and_then(|source| source.html.as_ref()).map(|state| state.slide),
                "slide_count": self.source.as_ref().and_then(|source| source.html.as_ref()).map(|state| state.slide_count()),
                "error": self.source.as_ref().and_then(|source| source.html.as_ref()).and_then(|state| state.error.as_ref()),
                "fullscreen": ctx.input(|input| input.viewport().fullscreen.unwrap_or(false)),
                "native": self.html_viewer.inspect(),
                "geometry": crate::html_presentation_ui::inspect_geometry(ctx),
            })),
            "app.utilities.list" => control::ok(json!({
                "tools": crate::utilities::available_tools().map(|tool| json!({
                    "id": tool.id, "name": tool.name, "category": tool.category,
                    "description": tool.description, "input_label": tool.input_label,
                    "fields": tool.fields.iter().map(|field| json!({
                        "key": field.key, "label": field.label, "default": field.default,
                        "kind": match field.kind {
                            polymath_local_tools::FieldKind::Text => "text",
                            polymath_local_tools::FieldKind::Secret => "secret",
                            polymath_local_tools::FieldKind::Multiline => "multiline",
                            polymath_local_tools::FieldKind::Number => "number",
                            polymath_local_tools::FieldKind::Choice(_) => "choice",
                        },
                        "choices": match field.kind {
                            polymath_local_tools::FieldKind::Choice(choices) => Some(choices),
                            _ => None,
                        }
                    })).collect::<Vec<_>>()
                })).collect::<Vec<_>>()
            })),
            "app.utilities.inspect" => control::ok(self.utilities.inspect()),
            "app.utilities.browse" => {
                match p
                    .get("category")
                    .map(|value| value.as_str())
                    .unwrap_or(Some(""))
                {
                    Some(category) => match self.utilities.browse(category) {
                        Ok(()) => {
                            self.activate(Workspace::Utilities, ctx);
                            control::ok(self.utilities.inspect())
                        }
                        Err(error) => control::error(error),
                    },
                    None => control::error("Category must be text"),
                }
            }
            "app.utilities.preview.inspect" => {
                let active = self.active == Workspace::Utilities;
                let key = self.utilities.preview_key().filter(|_| active);
                control::ok(json!({
                    "key": key,
                    "native": if key.is_some() { self.html_viewer.inspect() }
                        else { json!({"ready": false, "visible": false}) },
                }))
            }
            "app.utilities.reset" => match p.get("id").and_then(Value::as_str) {
                Some(id) => match self.utilities.reset(id) {
                    Ok(()) => control::ok(self.utilities.inspect()),
                    Err(error) => control::error(error),
                },
                None => control::error("Provide the tool id whose work should be cleared"),
            },
            "app.utilities.open" | "app.utilities.run" => {
                if self.utilities.is_busy() {
                    control::error("Wait for the current utility operation to finish")
                } else {
                    let result = (|| -> Result<(), String> {
                        let id = p
                            .get("id")
                            .and_then(Value::as_str)
                            .ok_or("Provide a tool id")?;
                        self.utilities.select(id)?;
                        if p.get("input").is_some() || p.get("parameters").is_some() {
                            let input = p
                                .get("input")
                                .map(|value| value.as_str().ok_or("Input must be text"))
                                .transpose()?
                                .unwrap_or_else(|| self.utilities.current_input())
                                .to_owned();
                            let parameters = p
                                .get("parameters")
                                .cloned()
                                .map(serde_json::from_value)
                                .transpose()
                                .map_err(|_| "Parameters must be an object of string values")?
                                .unwrap_or_default();
                            self.utilities.set_input(input, parameters)?;
                        }
                        self.activate(Workspace::Utilities, ctx);
                        if req.method == "app.utilities.run" {
                            self.utilities.start(ctx);
                        }
                        Ok(())
                    })();
                    match result {
                        Ok(()) => control::ok(self.utilities.inspect()),
                        Err(error) => control::error(error),
                    }
                }
            }
            "app.window.close" => {
                let background = self.close_main_window(ctx);
                control::ok(json!({"background":background}))
            }
            "app.window.show" => {
                Self::show_main_window(ctx);
                control::ok(json!({"visible":true}))
            }
            "app.ai.inspect" => control::ok(self.ai.inspect()),
            "app.ai.open" => {
                self.open_ai();
                control::ok(self.ai.inspect())
            }
            "app.ai.generate" => {
                if p.get("model")
                    .and_then(Value::as_str)
                    .is_some_and(|model| model != "system")
                {
                    control::error(
                        "This build supports the on-device Apple model only; Private Cloud Compute requires an Apple app entitlement",
                    )
                } else if let (Some(text), Some(instruction)) = (
                    p.get("text").and_then(Value::as_str),
                    p.get("instruction").and_then(Value::as_str),
                ) {
                    self.ai.visible = true;
                    self.ai.set_request(text, instruction);
                    self.ai.start(ctx);
                    control::ok(self.ai.inspect())
                } else {
                    control::error("Provide text and instruction for the on-device Apple model")
                }
            }
            "app.ai.close" => {
                self.ai.close();
                control::ok(self.ai.inspect())
            }
            "app.ai.insert" => match self.insert_ai_in_writer() {
                Ok(()) => control::ok(self.ai.inspect()),
                Err(error) => control::error(error),
            },
            "app.workspace" => match p
                .get("workspace")
                .and_then(Value::as_str)
                .ok_or_else(|| "missing workspace".to_string())
                .and_then(Workspace::parse)
            {
                Ok(w) => {
                    self.activate(w, ctx);
                    control::ok(self.summary())
                }
                Err(e) => control::error(e),
            },
            "app.open" => match p.get("path").and_then(Value::as_str) {
                Some(path) => match if p.get("edit").and_then(Value::as_bool) == Some(true) {
                    self.open_for_edit(path, ctx)
                } else {
                    self.open(path, ctx)
                } {
                    Ok(v) => control::ok(v),
                    Err(e) => control::error(e),
                },
                None => control::error("missing path"),
            },
            "app.preview" => match p.get("path").and_then(Value::as_str) {
                Some(path) => match self.open_in_reader(path, ctx) {
                    Ok(v) => control::ok(v),
                    Err(e) => control::error(e),
                },
                None => control::error("missing path"),
            },
            "app.presentation.start" => {
                let path = p
                    .get("path")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| self.editable_reader_path());
                match path {
                    Some(path) => {
                        let from = p.get("from").and_then(Value::as_u64).unwrap_or(0) as usize;
                        match self.present_slides(&path, from, ctx) {
                            Ok(()) => {
                                ctx.request_repaint();
                                control::ok(
                                    json!({"workspace":"slides","show":true,"from":from,"path":path}),
                                )
                            }
                            Err(error) => control::error(error),
                        }
                    }
                    None => control::error("Open a presentation in Reader or provide a path"),
                }
            }
            "app.presentation.end" => {
                if self.slides.show.take().is_some() {
                    self.slides
                        .media
                        .stop_owned(deckcraft_ui_egui::media::Owner::Show);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                    ctx.request_repaint();
                }
                control::ok(json!({"show":false}))
            }
            "app.video.inspect" => control::ok(self.video_editor.inspect()),
            "app.video.play" => match self.video_editor.play_preview() {
                Ok(()) => control::ok(self.video_editor.inspect()),
                Err(error) => control::error(error),
            },
            "app.video.pause" => {
                self.video_editor.pause_preview();
                control::ok(self.video_editor.inspect())
            }
            "app.video.close" => {
                if self.video_editor.close_opened_video() {
                    control::ok(self.video_editor.inspect())
                } else {
                    control::error("No open cut to close, or an export is running")
                }
            }
            "app.video.seek" => match p.get("seconds").and_then(Value::as_f64) {
                Some(seconds) => match self.video_editor.seek(seconds) {
                    Ok(()) => control::ok(self.video_editor.inspect()),
                    Err(error) => control::error(error),
                },
                None => control::error("Provide playhead seconds"),
            },
            "app.video.select" => match (
                p.get("kind").and_then(Value::as_str),
                p.get("id").and_then(Value::as_u64),
            ) {
                (Some(kind), Some(id)) => match self.video_editor.select_segment(kind, id) {
                    Ok(()) => control::ok(self.video_editor.inspect()),
                    Err(error) => control::error(error),
                },
                _ => control::error("Provide segment kind and id"),
            },
            "app.video.split" => match self.video_editor.split_selected() {
                Ok(()) => control::ok(self.video_editor.inspect()),
                Err(error) => control::error(error),
            },
            "app.video.delete" => match self.video_editor.delete_selected() {
                Ok(()) => control::ok(self.video_editor.inspect()),
                Err(error) => control::error(error),
            },
            "app.video.transition" => {
                let kind = match p.get("kind").and_then(Value::as_str) {
                    Some("cut") => Some(crate::video_pipeline::TransitionKind::Cut),
                    Some("dissolve") => Some(crate::video_pipeline::TransitionKind::Dissolve),
                    Some("fadeblack") => Some(crate::video_pipeline::TransitionKind::FadeBlack),
                    Some("wipeleft") => Some(crate::video_pipeline::TransitionKind::WipeLeft),
                    Some("wiperight") => Some(crate::video_pipeline::TransitionKind::WipeRight),
                    Some("slideleft") => Some(crate::video_pipeline::TransitionKind::SlideLeft),
                    Some("slideright") => Some(crate::video_pipeline::TransitionKind::SlideRight),
                    _ => None,
                };
                match (
                    p.get("index").and_then(Value::as_u64),
                    kind,
                    p.get("duration").and_then(Value::as_f64),
                ) {
                    (Some(index), Some(kind), Some(duration)) => match self
                        .video_editor
                        .set_transition(index as usize, kind, duration)
                    {
                        Ok(()) => control::ok(self.video_editor.inspect()),
                        Err(error) => control::error(error),
                    },
                    _ => control::error("Provide boundary index, kind and duration"),
                }
            }
            "app.video.text.add" => {
                match (
                    p.get("text").and_then(Value::as_str),
                    p.get("start").and_then(Value::as_f64),
                    p.get("end").and_then(Value::as_f64),
                ) {
                    (Some(text), Some(start), Some(end)) => match self
                        .video_editor
                        .add_text_overlay(text.to_owned(), start, end)
                    {
                        Ok(()) => control::ok(self.video_editor.inspect()),
                        Err(error) => control::error(error),
                    },
                    _ => control::error("Provide title text, start and end seconds"),
                }
            }
            "app.video.add" => match p.get("path").and_then(Value::as_str) {
                Some(path) if crate::workspace::is_video_path(std::path::Path::new(path)) => {
                    match self.open_for_edit(path, ctx) {
                        Ok(value) => control::ok(value),
                        Err(error) => control::error(error),
                    }
                }
                _ => control::error("Choose a local video path"),
            },
            "app.video.trim" => {
                let index = p
                    .get("index")
                    .and_then(Value::as_u64)
                    .and_then(|value| usize::try_from(value).ok());
                let start = p.get("start").and_then(Value::as_f64);
                let end = p.get("end").and_then(Value::as_f64);
                match (index, start, end) {
                    (Some(index), Some(start), Some(end)) => {
                        match self.video_editor.set_clip_trim(index, start, end) {
                            Ok(()) => control::ok(self.video_editor.inspect()),
                            Err(error) => control::error(error),
                        }
                    }
                    _ => control::error("Provide clip index, start and end seconds"),
                }
            }
            "app.video.move" => {
                let from = p
                    .get("from")
                    .and_then(Value::as_u64)
                    .and_then(|value| usize::try_from(value).ok());
                let to = p
                    .get("to")
                    .and_then(Value::as_u64)
                    .and_then(|value| usize::try_from(value).ok());
                match (from, to) {
                    (Some(from), Some(to)) => match self.video_editor.move_clip(from, to) {
                        Ok(()) => control::ok(self.video_editor.inspect()),
                        Err(error) => control::error(error),
                    },
                    _ => control::error("Provide source and destination clip indexes"),
                }
            }
            "app.video.audio" => match p.get("path").and_then(Value::as_str) {
                Some(path) => match self.video_editor.set_audio_path(path.into(), ctx) {
                    Ok(()) => control::ok(self.video_editor.inspect()),
                    Err(error) => control::error(error),
                },
                None => control::error("Choose a local audio path"),
            },
            "app.video.audio.options" => {
                let start = p.get("start").and_then(Value::as_f64);
                let gain = p.get("gain").and_then(Value::as_f64);
                match (start, gain) {
                    (Some(start), Some(gain)) => {
                        match self.video_editor.set_audio_options(start, gain as f32) {
                            Ok(()) => control::ok(self.video_editor.inspect()),
                            Err(error) => control::error(error),
                        }
                    }
                    _ => control::error("Provide audio timeline start and gain"),
                }
            }
            "app.video.mute" => match p.get("original").and_then(Value::as_bool) {
                Some(mute) => {
                    self.video_editor.set_mute_original(mute);
                    control::ok(self.video_editor.inspect())
                }
                None => control::error("original must be a boolean"),
            },
            "app.video.quality" => {
                let quality = match p.get("preset").and_then(Value::as_str) {
                    Some("original") => Some(crate::video_pipeline::Quality::Original),
                    Some("high") => Some(crate::video_pipeline::Quality::High),
                    Some("balanced") => Some(crate::video_pipeline::Quality::Balanced),
                    Some("small") => Some(crate::video_pipeline::Quality::Small),
                    _ => None,
                };
                if let Some(quality) = quality {
                    self.video_editor.set_quality(quality);
                    control::ok(self.video_editor.inspect())
                } else {
                    control::error("preset must be original, high, balanced or small")
                }
            }
            "app.video.output" => match p.get("path").and_then(Value::as_str) {
                Some(path) => match self.video_editor.set_output_path(path.into()) {
                    Ok(()) => control::ok(self.video_editor.inspect()),
                    Err(error) => control::error(error),
                },
                None => control::error("Choose an output path"),
            },
            "app.video.export" => match self.video_editor.start_export() {
                Ok(()) => control::ok(self.video_editor.inspect()),
                Err(error) => control::error(error),
            },
            "app.image.fullscreen" => match (
                &mut self.image_preview,
                self.active == Workspace::Reader,
                p.get("enabled").and_then(Value::as_bool),
            ) {
                (Some(image), true, Some(enabled)) => {
                    image.set_fullscreen(ctx, enabled);
                    control::ok(image.inspect())
                }
                (_, _, None) => control::error("enabled must be a boolean"),
                _ => control::error("Open an image in Reader first"),
            },
            "app.reader.tabs" => control::ok(self.reader_tabs_json()),
            "app.editor.tabs" => control::ok(self.editor_tabs_json()),
            "app.editor.select" => match p.get("path").and_then(Value::as_str) {
                Some(path) if self.select_editor_tab_path(path) => {
                    ctx.request_repaint();
                    control::ok(self.editor_tabs_json())
                }
                _ => control::error("Choose a path in the current editor's open tabs"),
            },
            "app.editor.close" => match p.get("path").and_then(Value::as_str) {
                Some(path) if self.close_editor_tab_path(path) => {
                    ctx.request_repaint();
                    control::ok(self.editor_tabs_json())
                }
                _ => control::error(
                    "Choose a clean file tab in the current editor; save changes before closing",
                ),
            },
            "app.reader.split" => {
                if p.get("enabled").and_then(Value::as_bool) == Some(false) {
                    let _ = self.set_reader_secondary_tab(None, ctx);
                    control::ok(self.reader_tabs_json())
                } else {
                    let target = p
                        .get("id")
                        .and_then(Value::as_str)
                        .and_then(crate::reader_tabs::TabId::parse)
                        .or_else(|| {
                            p.get("path")
                                .and_then(Value::as_str)
                                .and_then(|path| self.find_reader_tab_by_path(path))
                        })
                        .or_else(|| {
                            (p.get("id").is_none() && p.get("path").is_none())
                                .then(|| {
                                    self.reader_tabs()
                                        .iter()
                                        .rev()
                                        .find(|tab| Some(tab.id) != self.active_reader_tab())
                                        .map(|tab| tab.id)
                                })
                                .flatten()
                        });
                    match target {
                        Some(id) if self.set_reader_secondary_tab(Some(id), ctx) => {
                            control::ok(self.reader_tabs_json())
                        }
                        _ => control::error("Choose a different open Reader tab for split view"),
                    }
                }
            }
            "app.latex.inspect" => control::ok(self.latex_inspect()),
            "app.latex.cancel" => {
                self.latex.cancel();
                control::ok(self.latex_inspect())
            }
            "app.latex.compile" => {
                let path = p
                    .get("path")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| self.source.as_ref().map(|file| file.path.clone()));
                match path {
                    Some(path) => {
                        let result = if crate::latex::is_source(std::path::Path::new(&path)) {
                            #[cfg(target_os = "windows")]
                            if let Err(error) =
                                crate::latex::ensure_local_source(std::path::Path::new(&path))
                            {
                                let _ = req.reply.send(control::error(error));
                                return;
                            }
                            self.open_in_reader(&path, ctx)
                                .and_then(|_| self.start_latex(&path, ctx))
                        } else {
                            Err("Choose a .tex, .latex or .ltx source file.".into())
                        };
                        match result {
                            Ok(()) => control::ok(self.latex_inspect()),
                            Err(error) => control::error(error),
                        }
                    }
                    None => control::error("Open a LaTeX source file or provide its path."),
                }
            }
            "app.latex.save" => {
                let path = p
                    .get("path")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| self.source.as_ref().map(|file| file.path.clone()));
                match path {
                    Some(path) => match self.save_latex_pdf(&path, ctx) {
                        Ok(()) => control::ok(json!({"saveDialog":true})),
                        Err(error) => control::error(error),
                    },
                    None => control::error("Choose a compiled LaTeX source."),
                }
            }
            "app.latex.preview" => {
                let path = p
                    .get("path")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| self.source.as_ref().map(|file| file.path.clone()));
                match path {
                    Some(path) => match self.show_latex_pdf(&path, ctx) {
                        Ok(()) => control::ok(self.reader_tabs_json()),
                        Err(error) => control::error(error),
                    },
                    None => control::error("Choose a compiled LaTeX source."),
                }
            }
            "app.source.goto" => match (
                self.active == Workspace::Reader,
                self.source.as_mut(),
                p.get("line")
                    .and_then(Value::as_u64)
                    .and_then(|line| usize::try_from(line).ok()),
            ) {
                (true, Some(source), Some(line)) => match source.go_to_line(line) {
                    Ok(()) => {
                        ctx.request_repaint();
                        control::ok(
                            json!({"path":source.path,"line":line,"lines":source.line_count()}),
                        )
                    }
                    Err(error) => control::error(error),
                },
                (true, Some(_), None) => control::error("line must be a one-based integer"),
                _ => control::error("Open a source file in Reader first"),
            },
            "app.reader.select" => match p
                .get("id")
                .and_then(Value::as_str)
                .and_then(crate::reader_tabs::TabId::parse)
                .or_else(|| {
                    p.get("path")
                        .and_then(Value::as_str)
                        .and_then(|path| self.find_reader_tab_by_path(path))
                }) {
                Some(id) if self.select_reader_tab(id, ctx) => control::ok(self.reader_tabs_json()),
                _ => control::error("Choose an open Reader tab by id"),
            },
            "app.reader.close" => {
                let target = p
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(crate::reader_tabs::TabId::parse)
                    .or_else(|| {
                        p.get("path")
                            .and_then(Value::as_str)
                            .and_then(|path| self.find_reader_tab_by_path(path))
                    });
                let closed = if let Some(id) = target {
                    self.close_reader_tab(id, ctx)
                } else if p.get("id").is_some() || p.get("path").is_some() {
                    false
                } else {
                    self.close_reader_item(ctx)
                };
                if closed {
                    control::ok(json!({"closeRequested":true,"workspace":self.active}))
                } else {
                    control::error("Open a file in Reader first")
                }
            }
            "app.media.inspect" => match &self.media {
                Some(media) if self.active == Workspace::Reader => control::ok(media.inspect()),
                _ => control::error("Open an audio or video file in Reader first"),
            },
            "app.media.queue" => match &self.media {
                Some(media) if self.active == Workspace::Reader => {
                    let offset = p
                        .get("offset")
                        .and_then(Value::as_u64)
                        .and_then(|value| usize::try_from(value).ok())
                        .unwrap_or(0);
                    let limit = p
                        .get("limit")
                        .and_then(Value::as_u64)
                        .and_then(|value| usize::try_from(value).ok())
                        .unwrap_or(50);
                    control::ok(media.queue_page(offset, limit))
                }
                _ => control::error("Open an audio or video file in Reader first"),
            },
            "app.media.play"
            | "app.media.pause"
            | "app.media.seek"
            | "app.media.next"
            | "app.media.previous"
            | "app.media.sort"
            | "app.media.volume"
            | "app.media.speed"
            | "app.media.fullscreen" => {
                if self.active != Workspace::Reader {
                    control::error("Open an audio or video file in Reader first")
                } else if let Some(media) = &mut self.media {
                    let action = match req.method.as_str() {
                        "app.media.play" => media.play(),
                        "app.media.pause" => {
                            media.pause();
                            Ok(())
                        }
                        "app.media.next" => media.adjacent(1),
                        "app.media.previous" => media.adjacent(-1),
                        "app.media.sort" => p
                            .get("by")
                            .and_then(Value::as_str)
                            .and_then(media_view::MediaView::sort_from_label)
                            .ok_or_else(|| "by must be name, artist or album".to_owned())
                            .map(|sort| media.set_sort(sort)),
                        "app.media.volume" => p
                            .get("value")
                            .and_then(Value::as_f64)
                            .ok_or_else(|| "value must be a number from 0 to 1".to_owned())
                            .and_then(|value| media.set_volume(value as f32)),
                        "app.media.speed" => p
                            .get("value")
                            .and_then(Value::as_f64)
                            .ok_or_else(|| {
                                "value must be a playback rate from 0.25 to 4".to_owned()
                            })
                            .and_then(|value| media.set_speed(value)),
                        "app.media.fullscreen" => p
                            .get("enabled")
                            .and_then(Value::as_bool)
                            .ok_or_else(|| "enabled must be a boolean".to_owned())
                            .and_then(|enabled| media.set_fullscreen(ctx, enabled)),
                        _ => p
                            .get("seconds")
                            .and_then(Value::as_f64)
                            .ok_or_else(|| "seconds must be a number".to_owned())
                            .and_then(|seconds| media.seek(seconds)),
                    };
                    match action {
                        Ok(()) => {
                            ctx.request_repaint();
                            control::ok(media.inspect())
                        }
                        Err(error) => control::error(error),
                    }
                } else {
                    control::error("Open an audio or video file in Reader first")
                }
            }
            "app.reader.favorites" => control::ok(
                json!({"files":self.reading_memory.favorites().iter().map(|path| json!({"path":path,"page":self.reading_memory.page(path).map(|page| page + 1)})).collect::<Vec<_>>()}),
            ),
            "app.reader.favorite" => {
                let path = p
                    .get("path")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| self.current_reader_path());
                match (path, p.get("value").and_then(Value::as_bool)) {
                    (Some(path), Some(value)) if std::path::Path::new(&path).is_file() => {
                        self.reading_memory.set_favorite(&path, value);
                        self.save_preferences();
                        control::ok(json!({"path":path,"favorite":value}))
                    }
                    (Some(_), Some(_)) => {
                        control::error("Favorite must be a local file that exists")
                    }
                    (None, _) => control::error("Open a file in Reader or provide a path"),
                    (_, None) => control::error("value must be a boolean"),
                }
            }
            "app.theme" => match p.get("dark").and_then(Value::as_bool) {
                Some(dark) => {
                    self.set_dark(dark, ctx);
                    control::ok(self.summary())
                }
                None => control::error("dark must be a boolean"),
            },
            "app.settings" => {
                if let Some(page) = p.get("page").and_then(Value::as_str) {
                    match crate::settings::Page::parse(page) {
                        Some(page) => self.settings_page = page,
                        None => {
                            let _ = req
                                .reply
                                .send(control::error("page must be appearance, voice, or files"));
                            return;
                        }
                    }
                }
                self.voice.panel_open = p.get("visible").and_then(Value::as_bool).unwrap_or(true);
                control::ok(
                    json!({"visible":self.voice.panel_open,"page":format!("{:?}",self.settings_page).to_lowercase()}),
                )
            }
            "app.dictation.global" => {
                if let Some(enabled) = p.get("enabled").and_then(Value::as_bool) {
                    self.global_dictation
                        .set_enabled(enabled, ctx, &self.voice.language);
                    self.save_preferences();
                }
                control::ok(json!({
                    "enabled": self.global_dictation.enabled,
                    "status": self.global_dictation.status,
                    "shortcut": self.global_dictation.display_shortcut(),
                }))
            }
            "app.quit" => {
                self.quit_requested = true;
                control::ok(json!({"requested":true,"dirtyWorkspaces":self.dirty_workspaces()}))
            }
            "app.quit.cancel" => {
                self.quit_requested = false;
                control::ok(json!({"cancelled":true}))
            }
            "app.folders.choose" => {
                self.pick(true, frame, ctx);
                control::ok(json!({"waitingForUser":true}))
            }
            "app.folders.list" => {
                control::ok(json!({"folders":self.folders,"listings":self.listing.listings}))
            }
            "app.folders.remove" => match p.get("path").and_then(Value::as_str) {
                Some(path) => {
                    self.folders.retain(|p| p != path);
                    self.listing.forget(path);
                    control::ok(json!({"folders":self.folders}))
                }
                None => control::error("missing path"),
            },
            "ui.screenshot" => {
                if !p
                    .get("path")
                    .and_then(Value::as_str)
                    .is_some_and(|path| std::path::Path::new(path).is_absolute())
                {
                    let _ = req
                        .reply
                        .send(control::error("Screenshot needs an absolute output path"));
                    return;
                }
                self.shots.push(Shot {
                    reply: req.reply,
                    path: p.get("path").and_then(Value::as_str).map(str::to_string),
                    after: 8,
                    started: Instant::now(),
                    issued: false,
                    captured: None,
                });
                ctx.request_repaint();
                return;
            }
            _ => {
                if let Some(name) = p.get("workspace").and_then(Value::as_str) {
                    match Workspace::parse(name) {
                        Ok(w) => self.activate(w, ctx),
                        Err(e) => {
                            let _ = req.reply.send(control::error(e));
                            return;
                        }
                    }
                }
                let forwarded = editor_params(p);
                let p = &forwarded;
                match self.active {
                    Workspace::Home => control::error(
                        "Choose an editor with app.workspace before sending editor commands",
                    ),
                    Workspace::Writer => {
                        let (request, rx) =
                            craft::automation::ControlRequest::new(&req.method, p.clone());
                        if self.writer_control.send(request.with_deadline()).is_err() {
                            let _ = req
                                .reply
                                .send(control::error("Writer control is unavailable"));
                        } else {
                            self.editor_pending.push((rx, req.reply, Instant::now()));
                        }
                        ctx.request_repaint();
                        return;
                    }
                    Workspace::Sheets => match gridcraft_ui_egui::control::handle(
                        &mut self.sheets,
                        ctx,
                        &req.method,
                        p,
                    ) {
                        gridcraft_ui_egui::control::Outcome::Done(v) => v,
                        _ => control::error("Use ui.screenshot on Polymath"),
                    },
                    Workspace::Slides => {
                        let (request, _) =
                            deckcraft_ui_egui::control::ControlRequest::new(&req.method, p.clone());
                        match deckcraft_ui_egui::control::handle(&mut self.slides, ctx, &request) {
                            deckcraft_ui_egui::control::Outcome::Done(v) => v,
                            _ => control::error("Use ui.screenshot on Polymath"),
                        }
                    }
                    Workspace::Reader | Workspace::Tools => {
                        if self.active == Workspace::Reader
                            && let Some(epub) = &self.epub_preview
                        {
                            let response = if matches!(
                                req.method.as_str(),
                                "document.inspect" | "ui.inspect"
                            ) {
                                control::ok(epub.inspect())
                            } else {
                                control::error(
                                    "EPUB books are read-only. Use the chapter controls in Reader.",
                                )
                            };
                            let _ = req.reply.send(response);
                            return;
                        }

                        if self.active == Workspace::Reader
                            && let Some(image) = &self.image_preview
                        {
                            if matches!(req.method.as_str(), "document.inspect" | "ui.inspect") {
                                let _ = req.reply.send(control::ok(image.inspect()));
                                return;
                            }
                            let _ = req.reply.send(control::error("Images are read-only in Reader. Choose Edit in Images to change the original."));
                            return;
                        }
                        if self.active == Workspace::Reader
                            && let Some(media) = &self.media
                        {
                            if matches!(req.method.as_str(), "document.inspect" | "ui.inspect") {
                                let _ = req.reply.send(control::ok(media.inspect()));
                                return;
                            }
                            let _ = req
                                .reply
                                .send(control::error("Media playback is read-only in Reader."));
                            return;
                        }
                        if self.active == Workspace::Reader
                            && let Some(path) = self.active_office_preview_path()
                            && matches!(req.method.as_str(), "document.inspect" | "ui.inspect")
                        {
                            let _ = req.reply.send(control::ok(json!({"kind":"officePreview","path":path,"readOnly":true,"pdf":self.reader.session.docs().len()})));
                            return;
                        }
                        if self.active == Workspace::Reader
                            && self.active_office_preview_path().is_some()
                            && !matches!(req.method.as_str(), "ui.state" | "ui.commands")
                        {
                            let _ = req.reply.send(control::error("Office previews are read-only. Open the original in Writer, Sheets or Slides to edit it."));
                            return;
                        }
                        if self.active == Workspace::Reader
                            && let Some(source) = &self.source
                        {
                            if req.method == "document.inspect" || req.method == "ui.inspect" {
                                let _ = req.reply.send(control::ok(json!({"kind":"source","path":source.path,"language":source.language,"lines":source.line_count(),"text":source.text})));
                                return;
                            }
                            let _ = req.reply.send(control::error("Source files are read-only in Reader. Open the file in an editor to change it."));
                            return;
                        }
                        if req.method == "engine.execute"
                            && p.get("params").is_some_and(|v| {
                                !v.is_null() && v.as_object().is_none_or(|o| !o.is_empty())
                            })
                        {
                            let _ = req.reply.send(control::error("Reader UI commands take an ID only. Use ui.set for view options or the Reader CLI for parameterized PDF operations."));
                            return;
                        }
                        let (method, params) = match req.method.as_str() {
                            "document.inspect" => ("ui.state", p.clone()),
                            "engine.commands" => ("ui.commands", p.clone()),
                            "engine.execute" => ("ui.command", json!({"id":p["command"]})),
                            _ => (req.method.as_str(), p.clone()),
                        };
                        let (request, rx) = craft::automation::ControlRequest::new(method, params);
                        if self.pdf_control.send(request.with_deadline()).is_err() {
                            let _ = req.reply.send(control::error("Editor control closed"));
                            return;
                        }
                        self.editor_pending.push((rx, req.reply, Instant::now()));
                        return;
                    }
                    Workspace::Images => {
                        if req.method == "document.inspect" {
                            let ui = lightcraft_ui_egui::control::inspect(&self.images, ctx);
                            let photo = self
                                .images
                                .session
                                .active()
                                .and_then(|_| self.images.run("photo.inspect", json!({})).ok());
                            control::ok(json!({"ui":ui,"photo":photo}))
                        } else {
                            let (request, rx) = lightcraft_ui_egui::control::ControlRequest::new(
                                &req.method,
                                p.clone(),
                            );
                            if self.images_control.send(request).is_err() {
                                let _ = req
                                    .reply
                                    .send(control::error("Images control is unavailable"));
                            } else {
                                self.editor_pending.push((rx, req.reply, Instant::now()));
                            }
                            ctx.request_repaint();
                            return;
                        }
                    }
                    Workspace::Video => {
                        if matches!(req.method.as_str(), "document.inspect" | "ui.inspect") {
                            control::ok(self.video_editor.inspect())
                        } else {
                            control::error(
                                "Use the Video workspace timeline to trim, arrange and export clips",
                            )
                        }
                    }
                    Workspace::Compress => control::error(
                        "Compress uses the native queue. Add files in its workspace.",
                    ),
                    Workspace::Utilities => {
                        if matches!(req.method.as_str(), "document.inspect" | "ui.inspect") {
                            control::ok(self.utilities.inspect())
                        } else {
                            control::error(
                                "Use app.utilities.list, app.utilities.open or app.utilities.run",
                            )
                        }
                    }
                    Workspace::Android => control::error(
                        "Android files uses the native USB browser. Select a phone in its workspace.",
                    ),
                    Workspace::Whiteboard => control::error(
                        "Whiteboard uses the native canvas. Draw and arrange items in its workspace.",
                    ),
                }
            }
        };
        let _ = req.reply.send(result);
        ctx.request_repaint();
    }
    pub(crate) fn issue_shots(&mut self, ctx: &egui::Context) {
        for shot in &mut self.shots {
            if !shot.issued {
                if shot.after > 0 {
                    shot.after -= 1;
                    ctx.request_repaint();
                } else {
                    let (send, receive) = std::sync::mpsc::channel();
                    let wake = ctx.clone();
                    ctx.request_screenshot(move |image| {
                        let _ = send.send(image);
                        wake.request_repaint();
                    });
                    shot.captured = Some(receive);
                    shot.issued = true;
                }
            }
        }
    }
    pub(crate) fn collect_shots(&mut self, ctx: &egui::Context) {
        self.shots.retain(|shot| {
            if let Some(image) = shot
                .captured
                .as_ref()
                .and_then(|receiver| receiver.try_recv().ok())
                && shot.issued
            {
                let _ = shot
                    .reply
                    .send(save_screenshot(&image, shot.path.as_deref()));
                false
            } else if shot.started.elapsed() > Duration::from_secs(15) {
                let _ = shot.reply.send(control::error(
                    "Screenshot timed out; bring Polymath to the front",
                ));
                false
            } else {
                true
            }
        });
    }
}

fn save_screenshot(image: &egui::ColorImage, path: Option<&str>) -> Value {
    let rgba: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_array())
        .collect();
    let result = craft::automation::screenshot::encode_png(image.size[0], image.size[1], &rgba)
        .and_then(|png| {
            if let Some(path) = path {
                wordcraft_ui_egui::control::write_automation_file(path, &png)?;
                Ok(json!({"path":path,"width":image.size[0],"height":image.size[1]}))
            } else {
                use base64::Engine;
                Ok(json!({"png":base64::engine::general_purpose::STANDARD.encode(png),"width":image.size[0],"height":image.size[1]}))
            }
        });
    match result {
        Ok(value) => control::ok(value),
        Err(error) => control::error(error),
    }
}
