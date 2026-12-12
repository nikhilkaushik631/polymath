//! Original egui request workbench. All externally observable actions are typed intents.
use super::model::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use egui::{Align, Color32, FontId, RichText, Ui, vec2};
use polymath_request_tools as request_core;
use request_core::{Header, model::METHODS};
use std::sync::Arc;

struct BoundedText<'a> {
    text: &'a mut String,
    limit: usize,
    rejected: bool,
}
impl egui::TextBuffer for BoundedText<'_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<BoundedText<'static>>()
    }
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.text
    }
    fn insert_text(&mut self, text: &str, index: egui::text::CharIndex) -> usize {
        if self.text.len().saturating_add(text.len()) > self.limit {
            self.rejected = true;
            0
        } else {
            egui::TextBuffer::insert_text(self.text, text, index)
        }
    }
    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        egui::TextBuffer::delete_char_range(self.text, range);
    }
}

pub struct Theme {
    pub surface: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub outline: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub error: Color32,
    pub body: FontId,
    pub heading: FontId,
    pub mono: FontId,
}
pub struct Frame {
    pub route: Route,
    pub narrow: bool,
    pub exports_busy: bool,
    /// Host checks active root viewport, absence of modal/picker and input ownership.
    pub allow_url_shortcut: bool,
}
fn prose(ui: &mut Ui, value: &str, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(value).font(t.body.clone()).color(t.muted)).wrap());
    });
}
fn heading(ui: &mut Ui, value: &str, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
        ui.add(egui::Label::new(RichText::new(value).font(t.heading.clone()).color(t.ink)).wrap());
    });
}
fn error(ui: &mut Ui, value: &str, t: &Theme) {
    ui.with_layout(egui::Layout::top_down(Align::Min), |ui| {
        ui.add(
            egui::Label::new(
                RichText::new("Could not complete this action")
                    .color(t.error)
                    .strong(),
            )
            .wrap(),
        );
        ui.add(egui::Label::new(RichText::new(value).color(t.ink)).wrap());
    });
}
fn action(ui: &mut Ui, label: &str, primary: bool, enabled: bool, t: &Theme, f: &Frame) -> bool {
    let response = ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).font(t.body.clone()).color(if primary {
            t.on_accent
        } else {
            t.ink
        }))
        .fill(if primary { t.accent } else { t.surface })
        .stroke(egui::Stroke::new(
            1.0,
            if primary { t.accent } else { t.outline },
        ))
        .min_size(vec2(0.0, if f.narrow { 44.0 } else { 34.0 }))
        .wrap(),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            4.0,
            egui::Stroke::new(2.0, t.accent),
            egui::StrokeKind::Outside,
        );
    }
    response.clicked()
}
fn choice(ui: &mut Ui, label: &str, selected: bool, t: &Theme, f: &Frame) -> bool {
    let response = ui.add(
        egui::Button::new(RichText::new(label).font(t.body.clone()).color(t.ink))
            .fill(t.surface)
            .stroke(egui::Stroke::new(
                if selected { 2.0 } else { 1.0 },
                if selected { t.accent } else { t.outline },
            ))
            .min_size(vec2(0.0, if f.narrow { 44.0 } else { 34.0 }))
            .wrap(),
    );
    response.clicked()
}
fn input(
    ui: &mut Ui,
    id: &str,
    label: &str,
    value: &mut String,
    secret: bool,
    limit: usize,
    t: &Theme,
    f: &Frame,
) -> egui::Response {
    let l = ui.label(RichText::new(label).color(t.ink).font(t.body.clone()));
    let previous = value.clone();
    let mut buffer = BoundedText {
        text: value,
        limit,
        rejected: false,
    };
    let r = ui
        .add(
            egui::TextEdit::singleline(&mut buffer)
                .id_salt(id)
                .font(t.body.clone())
                .password(secret)
                .char_limit(limit)
                .desired_width(f32::INFINITY)
                .min_size(vec2(0.0, if f.narrow { 40.0 } else { 30.0 })),
        )
        .labelled_by(l.id);
    if buffer.rejected {
        *buffer.text = previous;
        prose(
            ui,
            "Input exceeded its UTF-8 byte limit; the previous value was kept.",
            t,
        );
    }
    ui.painter().rect_stroke(
        r.rect,
        4.0,
        egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
        egui::StrokeKind::Inside,
    );
    r
}
fn editor(
    ui: &mut Ui,
    id: &str,
    label: &str,
    text: &mut String,
    limit: usize,
    rows: usize,
    t: &Theme,
) -> bool {
    let l = ui.label(RichText::new(label).color(t.ink));
    let previous = text.clone();
    let mut buffer = BoundedText {
        text,
        limit,
        rejected: false,
    };
    let editor_id = ui.make_persistent_id((id, "editor"));
    let reveal = ui.ctx().input(|i| {
        i.has_accesskit_action_request(editor_id, egui::accesskit::Action::ScrollIntoView)
    });
    let scroll = egui::ScrollArea::vertical()
        .id_salt((id, "scroll"))
        .max_height(190.0)
        .min_scrolled_height(128.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut buffer)
                    .id(editor_id)
                    .font(t.mono.clone())
                    .char_limit(limit)
                    .desired_width(f32::INFINITY)
                    .desired_rows(rows),
            )
            .labelled_by(l.id)
        });
    let r = scroll.inner;
    let visible_editor = r.rect.intersect(scroll.inner_rect);
    ui.painter().rect_stroke(
        visible_editor,
        4.0,
        egui::Stroke::new(1.0, if r.has_focus() { t.accent } else { t.outline }),
        egui::StrokeKind::Inside,
    );
    if reveal {
        ui.scroll_to_rect_animation(
            visible_editor,
            Some(Align::Center),
            egui::style::ScrollAnimation::none(),
        );
    }
    #[cfg(test)]
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            egui::Id::unique(("request-editor-geometry", id)),
            (
                r.rect,
                scroll.inner_rect.intersect(ui.clip_rect()),
                visible_editor,
            ),
        );
    });
    if buffer.rejected {
        *buffer.text = previous;
        prose(
            ui,
            "Input exceeded its UTF-8 byte limit; the previous value was kept.",
            t,
        );
        return false;
    }
    r.changed()
}
fn read_only(ui: &mut Ui, id: &str, label: &str, text: &str, t: &Theme, f: &Frame) {
    let bounded = preview(text);
    let l = ui.label(RichText::new(label).color(t.ink));
    let editor_id = ui.make_persistent_id((id, "editor"));
    let reveal = ui.ctx().input(|i| {
        i.has_accesskit_action_request(editor_id, egui::accesskit::Action::ScrollIntoView)
    });
    let out = egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(if f.narrow { 220.0 } else { 440.0 })
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
        .show(ui, |ui| {
            let mut view = bounded;
            ui.add(
                egui::TextEdit::multiline(&mut view)
                    .id(editor_id)
                    .font(t.mono.clone())
                    .desired_width(f32::INFINITY)
                    .desired_rows(8),
            )
            .labelled_by(l.id);
        });
    if reveal {
        ui.scroll_to_rect(out.inner_rect, Some(Align::Min));
    }
    if bounded.len() < text.len() {
        prose(
            ui,
            "Preview shows the first 256 KiB. Copy and Save retain the complete content.",
            t,
        );
    }
}
fn checkbox(ui: &mut Ui, value: &mut bool, label: &str, t: &Theme, f: &Frame) -> bool {
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, t.outline);
        ui.spacing_mut().interact_size.y = if f.narrow { 44.0 } else { 34.0 };
        ui.add(egui::Checkbox::new(value, label)).changed()
    })
    .inner
}
fn import_panel(ui: &mut Ui, s: &mut State, a: &mut Vec<Intent>, t: &Theme, f: &Frame) {
    heading(ui, "Import a cURL request", t);
    prose(
        ui,
        "Parsed locally as text. Import never runs a command or sends a request. Applying replaces the current request draft.",
        t,
    );
    if editor(
        ui,
        "curl-import",
        "cURL command",
        &mut s.import_text,
        request_core::model::MAX_INPUT,
        5,
        t,
    ) {
        s.import_edited();
    }
    if let Some(message) = &s.import_error {
        error(ui, message, t);
    }
    ui.horizontal_wrapped(|ui| {
        if action(
            ui,
            "Apply import",
            true,
            s.importing.is_none() && s.sending.is_none(),
            t,
            f,
        ) {
            if let Some(i) = s.begin_import() {
                a.push(i);
            }
        }
        if action(ui, "Cancel import", false, true, t, f) {
            s.cancel_import();
        }
    });
    if s.importing.is_some() {
        prose(ui, "Checking command…", t);
    }
    ui.separator();
}
fn task_strip(ui: &mut Ui, s: &mut State, a: &mut Vec<Intent>, t: &Theme, f: &Frame) {
    // Family-owned work survives route changes. Cancellation stays above the
    // draft/import panes, including on the offline converter route.
    if s.sending.is_some() {
        ui.horizontal_wrapped(|ui| {
            if action(
                ui,
                if s.cancelling {
                    "Cancelling…"
                } else {
                    "Cancel request"
                },
                false,
                !s.cancelling,
                t,
                f,
            ) {
                if let Some(intent) = s.cancel_send() {
                    a.push(intent);
                }
            }
            prose(ui, "HTTP request in progress", t);
        });
        ui.separator();
    }
}
fn request_head(
    ui: &mut Ui,
    s: &mut State,
    a: &mut Vec<Intent>,
    t: &Theme,
    f: &Frame,
    show_import: bool,
) {
    let mut changed = false;
    let mut send = false;
    ui.add_enabled_ui(s.sending.is_none(), |ui| {
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_label("Method")
                .selected_text(&s.request.method)
                .show_ui(ui, |ui| {
                    for method in METHODS {
                        changed |= ui
                            .selectable_value(&mut s.request.method, (*method).into(), *method)
                            .changed();
                    }
                });
            if show_import && action(ui, "Import cURL", false, true, t, f) {
                s.import_open = true;
            }
        });
        let r = input(
            ui,
            "request-url",
            "Request URL",
            &mut s.request.url,
            false,
            16 * 1024,
            t,
            f,
        );
        changed |= r.changed();
        send = f.route == Route::Http
            && f.allow_url_shortcut
            && r.lost_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter));
    });
    if changed {
        s.changed();
    }
    ui.horizontal_wrapped(|ui| {
        if f.route == Route::Http {
            if s.sending.is_none() && (action(ui, "Send request", true, true, t, f) || send) {
                if let Some(i) = s.begin_send() {
                    a.push(i);
                }
            }
        }
    });
}
fn headers(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> bool {
    let mut changed = false;
    let mut remove = None;
    heading(ui, "Headers", t);
    prose(
        ui,
        "Enabled rows keep their order, including repeated names.",
        t,
    );
    checkbox(
        ui,
        &mut s.reveal_headers,
        "Reveal sensitive header values",
        t,
        f,
    );
    for (index, header) in s.request.headers.iter_mut().enumerate() {
        ui.push_id(("header", index), |ui| {
            ui.horizontal_wrapped(|ui| {
                changed |= checkbox(
                    ui,
                    &mut header.enabled,
                    &format!("Header {}", index + 1),
                    t,
                    f,
                );
                if action(ui, "Remove", false, true, t, f) {
                    remove = Some(index);
                }
            });
            let secret = !s.reveal_headers
                && [
                    "authorization",
                    "cookie",
                    "proxy-authorization",
                    "x-api-key",
                ]
                .iter()
                .any(|n| header.name.eq_ignore_ascii_case(n));
            if f.narrow {
                changed |=
                    input(ui, "name", "Name", &mut header.name, false, 65536, t, f).changed();
                changed |=
                    input(ui, "value", "Value", &mut header.value, secret, 65536, t, f).changed();
            } else {
                ui.columns(2, |cols| {
                    changed |= input(
                        &mut cols[0],
                        "name",
                        "Name",
                        &mut header.name,
                        false,
                        65536,
                        t,
                        f,
                    )
                    .changed();
                    changed |= input(
                        &mut cols[1],
                        "value",
                        "Value",
                        &mut header.value,
                        secret,
                        65536,
                        t,
                        f,
                    )
                    .changed();
                });
            }
            ui.add_space(6.0);
        });
    }
    if let Some(index) = remove {
        s.request.headers.remove(index);
        changed = true;
    }
    if action(ui, "Add header", false, s.request.headers.len() < 128, t, f) {
        s.request.headers.push(Header {
            name: String::new(),
            value: String::new(),
            enabled: true,
        });
        changed = true;
    }
    if !s.request.suppressed_headers.is_empty() {
        prose(ui, "Imported header suppression", t);
        let mut remove = None;
        for (index, name) in s.request.suppressed_headers.iter().enumerate() {
            ui.push_id(("suppressed", index), |ui| {
                ui.horizontal_wrapped(|ui| {
                    prose(ui, name, t);
                    if action(ui, "Remove suppression", false, true, t, f) {
                        remove = Some(index);
                    }
                });
            });
        }
        if let Some(index) = remove {
            s.request.suppressed_headers.remove(index);
            changed = true;
        }
    }
    changed
}
fn request_options(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) {
    let mut changed = false;
    ui.add_enabled_ui(s.sending.is_none(),|ui| {
        changed|=headers(ui,s,t,f);
        ui.separator();heading(ui,"Body",t);
        ui.horizontal_wrapped(|ui| {for (id,label) in [("none","None"),("json","JSON"),("text","Text"),("form","Form")] {
            if choice(ui,label,s.request.body.mode==id,t,f) {s.request.body.mode=id.into();changed=true;}
        }});
        if s.request.body.mode!="none" {
            if s.binary_body {
                prose(ui,"This body contains non-UTF-8 bytes. The exact imported bytes are retained; text editing is unavailable.",t);
                if action(ui,"Replace with empty text",false,true,t,f) {s.binary_body=false;s.body_text.clear();changed=true;}
            } else {changed|=editor(ui,"request-body","Body content",&mut s.body_text,request_core::model::MAX_INPUT,6,t);}
            if s.request.body.mode=="form" {prose(ui,"Use already encoded form text, such as name=Ada&role=admin.",t);}
            if matches!(s.request.method.as_str(),"GET"|"HEAD") {error(ui,"GET and HEAD cannot have an explicit body. Choose None or another method.",t);}
        }
        egui::CollapsingHeader::new("Request limits & redirects").id_salt("request-limits").show(ui,|ui| {
            changed|=checkbox(ui,&mut s.request.redirects.follow,"Follow redirects",t,f);
            for (name,value,range) in [("Overall timeout (ms)",&mut s.request.timeout_ms,1..=120000),("Connect timeout (ms)",&mut s.request.connect_timeout_ms,1..=120000)] {
                ui.horizontal_wrapped(|ui| {let label=ui.label(name);changed|=ui.add(egui::DragValue::new(value).range(range)).labelled_by(label.id).changed();});
            }
            ui.horizontal_wrapped(|ui| {let label=ui.label("Maximum redirects");changed|=ui.add(egui::DragValue::new(&mut s.request.redirects.max).range(0..=10)).labelled_by(label.id).changed();});
            changed|=checkbox(ui,&mut s.request.compressed,"Accept compressed responses",t,f);
            ui.horizontal_wrapped(|ui| {let label=ui.label("Receive budget (MiB)");changed|=ui.add(egui::DragValue::new(&mut s.receive_mib).range(1..=64)).labelled_by(label.id).changed();});
            prose(ui,"TLS verification stays on. Credentials are removed on cross-origin redirects. The host checks both received and decoded bytes.",t);
        });
        for note in &s.request.notes {prose(ui,note,t);}
    });
    if changed {
        s.sync_body();
        s.changed();
    }
}
fn code_panel(ui: &mut Ui, s: &mut State, a: &mut Vec<Intent>, t: &Theme, f: &Frame) {
    heading(ui, "Generated code", t);
    let before = s.target.clone();
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_label("Target")
            .selected_text(
                TARGETS
                    .iter()
                    .find(|(id, _)| *id == s.target)
                    .map(|(_, v)| *v)
                    .unwrap_or("cURL"),
            )
            .show_ui(ui, |ui| {
                for (id, label) in TARGETS {
                    ui.selectable_value(&mut s.target, (*id).into(), *label);
                }
            });
    });
    if before != s.target {
        s.generating = None;
        s.needs_code = true;
        s.code_error = None;
    }
    prose(
        ui,
        "Generated locally; never executed. Copied code includes any credentials you supplied.",
        t,
    );
    if let Some(message) = &s.code_error {
        error(ui, message, t);
    }
    if s.generating.is_some() {
        prose(ui, "Updating code…", t);
    }
    let current = s.code_current();
    if let Some(code) = &s.code {
        if !current {
            prose(
                ui,
                "Previous code · update required before copying or saving.",
                t,
            );
        }
        ui.horizontal_wrapped(|ui| {
            if action(ui, "Copy code", false, current && !f.exports_busy, t, f) {
                a.push(Intent::Copy(code.text.clone()));
            }
            if action(ui, "Save code", false, current && !f.exports_busy, t, f) {
                a.push(Intent::Save {
                    filename: format!("request.{}", code.extension),
                    bytes: Arc::from(code.text.as_bytes()),
                });
            }
        });
        read_only(ui, "generated-code", "Code preview", &code.text, t, f);
        for note in &code.notes {
            prose(ui, note, t);
        }
    } else if s.generating.is_none() {
        prose(
            ui,
            "Edit the request or choose Update code to generate a local snippet.",
            t,
        );
    }
    if action(ui, "Update code", false, s.generating.is_none(), t, f) {
        s.needs_code = true;
    }
}
fn response_panel(ui: &mut Ui, s: &mut State, a: &mut Vec<Intent>, t: &Theme, f: &Frame) {
    heading(ui, "Response", t);
    let current = s.response_current();
    let Some(response) = &s.response else {
        prose(
            ui,
            if s.sending.is_some() {
                "Waiting for the complete response…"
            } else {
                "Send a request to inspect its status, headers and body."
            },
            t,
        );
        return;
    };
    if !current {
        prose(
            ui,
            "Previous request · this response is stale. Send again before copying or saving.",
            t,
        );
    }
    ui.horizontal_wrapped(|ui| {
        heading(
            ui,
            &format!("{} {}", response.status, response.status_text),
            t,
        );
        prose(
            ui,
            &format!(
                "{} ms · {} decoded bytes",
                response.elapsed_ms, response.decoded_bytes
            ),
            t,
        );
    });
    if s.import_error.is_some() {
        prose(
            ui,
            "Import was not applied. This response still belongs to the unchanged request.",
            t,
        );
    }
    prose(ui, &response.mime, t);
    egui::CollapsingHeader::new("Transfer details").show(ui,|ui| {
        prose(ui,&format!("{} encoded body bytes · {} received including redirects · {} redirects followed",response.encoded_bytes,response.received_bytes_total,response.redirects_followed),t);
        prose(ui,&format!("Content encoding: {}. Body previews and raw Save contain the complete unformatted decoded entity, not the compressed wire representation.",response.content_encoding),t);
        prose(ui,"Header names are normalized; status text is the standard status label.",t);
    });
    for note in &response.notes {
        prose(ui, note, t);
    }
    ui.horizontal_wrapped(|ui| {
        if choice(ui, "Body", s.response_tab == ResponseTab::Body, t, f) {
            s.response_tab = ResponseTab::Body;
        }
        if choice(
            ui,
            &format!("Headers ({})", response.headers.len()),
            s.response_tab == ResponseTab::Headers,
            t,
            f,
        ) {
            s.response_tab = ResponseTab::Headers;
        }
    });
    match s.response_tab {
        ResponseTab::Headers => {
            let text_lossless = response
                .headers
                .iter()
                .all(|h| std::str::from_utf8(&h.value).is_ok());
            if action(
                ui,
                "Copy headers",
                false,
                current && text_lossless && !f.exports_busy,
                t,
                f,
            ) {
                if let Some(text) = response.text_headers() {
                    a.push(Intent::Copy(text));
                }
            }
            if !text_lossless {
                prose(
                    ui,
                    "Some header values are not UTF-8. Text Copy is unavailable; copy each exact value as Base64.",
                    t,
                );
            }
            for (index, header) in response.headers.iter().enumerate() {
                ui.push_id(("response-header", index), |ui| {
                    ui.separator();
                    heading(ui, &header.name, t);
                    match std::str::from_utf8(&header.value) {
                        Ok(value) => {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(value).font(t.mono.clone()).color(t.ink),
                                )
                                .wrap()
                                .selectable(true),
                            );
                        }
                        Err(_) => {
                            prose(ui, "Non-UTF-8 value · Base64", t);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(STANDARD.encode(&header.value))
                                        .font(t.mono.clone())
                                        .color(t.ink),
                                )
                                .wrap()
                                .selectable(true),
                            );
                        }
                    }
                    if action(
                        ui,
                        &format!("Copy value {} as Base64", index + 1),
                        false,
                        current && !f.exports_busy,
                        t,
                        f,
                    ) {
                        a.push(Intent::Copy(STANDARD.encode(&header.value)));
                    }
                });
            }
        }
        ResponseTab::Body => {
            let prepared = &response.preview;
            ui.horizontal_wrapped(|ui| {
                if action(
                    ui,
                    "Copy body",
                    false,
                    current && prepared.utf8 && !f.exports_busy,
                    t,
                    f,
                ) {
                    a.push(Intent::CopyBytes {
                        bytes: response.body.clone(),
                        base64: false,
                    });
                }
                if action(ui, "Copy Base64", false, current && !f.exports_busy, t, f) {
                    a.push(Intent::CopyBytes {
                        bytes: response.body.clone(),
                        base64: true,
                    });
                }
                if action(ui, "Save raw body", false, current && !f.exports_busy, t, f) {
                    a.push(Intent::Save {
                        filename: "response.bin".into(),
                        bytes: response.body.clone(),
                    });
                }
            });
            if prepared.utf8 {
                prose(
                    ui,
                    "Exact UTF-8 text · JSON numbers and original spacing are preserved",
                    t,
                );
                read_only(
                    ui,
                    "response-body",
                    "Unformatted decoded body",
                    &prepared.text,
                    t,
                    f,
                );
                if prepared.truncated {
                    prose(
                        ui,
                        "Preview is truncated; Copy body and Save use all decoded bytes.",
                        t,
                    );
                }
            } else {
                prose(
                    ui,
                    "Binary decoded body · not lossless UTF-8. Copy Base64 or save the exact decoded bytes.",
                    t,
                );
                read_only(
                    ui,
                    "response-base64",
                    "Base64 preview",
                    &prepared.text,
                    t,
                    f,
                );
                if prepared.truncated {
                    prose(
                        ui,
                        "Preview is truncated; Copy Base64 and Save use all decoded bytes.",
                        t,
                    );
                }
            }
        }
    }
}
/// Paint only. Host owns every intent, advances worker replies and supplies a theme.
pub fn show(ui: &mut Ui, s: &mut State, t: &Theme, f: &Frame) -> Vec<Intent> {
    let mut a = Vec::new();
    task_strip(ui, s, &mut a, t, f);
    if f.route == Route::Converter {
        prose(ui, "Offline conversion · no request is sent here", t);
    }
    if f.route == Route::Converter && s.import_open {
        // An open converter import leads with its actual input and Apply action.
        // The retained draft remains editable without competing with that task.
        import_panel(ui, s, &mut a, t, f);
        egui::CollapsingHeader::new("Current request")
            .show(ui, |ui| request_head(ui, s, &mut a, t, f, false));
    } else {
        request_head(ui, s, &mut a, t, f, true);
        if s.import_open {
            import_panel(ui, s, &mut a, t, f);
        }
    }
    if let Some(message) = &s.error {
        error(ui, message, t);
    }
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        if choice(
            ui,
            "Headers & body",
            s.request_tab == RequestTab::Request,
            t,
            f,
        ) {
            s.request_tab = RequestTab::Request;
        }
        if choice(ui, "Code", s.request_tab == RequestTab::Code, t, f) {
            s.request_tab = RequestTab::Code;
        }
    });
    // Each pane retains at least ~366 logical points at this content width.
    let split = !f.narrow && ui.available_width() >= 740.0;
    if split {
        ui.columns(2, |columns| {
            match s.request_tab {
                RequestTab::Request => request_options(&mut columns[0], s, t, f),
                RequestTab::Code => code_panel(&mut columns[0], s, &mut a, t, f),
            }
            if f.route == Route::Http {
                response_panel(&mut columns[1], s, &mut a, t, f);
            } else {
                match s.request_tab {
                    RequestTab::Code => request_options(&mut columns[1], s, t, f),
                    RequestTab::Request => code_panel(&mut columns[1], s, &mut a, t, f),
                }
            }
        });
    } else {
        match s.request_tab {
            RequestTab::Request => request_options(ui, s, t, f),
            RequestTab::Code => code_panel(ui, s, &mut a, t, f),
        }
        ui.separator();
        if f.route == Route::Http {
            response_panel(ui, s, &mut a, t, f);
        } else if s.request_tab == RequestTab::Code {
            egui::CollapsingHeader::new("Edit headers & body")
                .show(ui, |ui| request_options(ui, s, t, f));
        }
    }
    if (s.request_tab == RequestTab::Code || (split && f.route == Route::Converter))
        && s.needs_code
        && s.generating.is_none()
    {
        if let Some(intent) = s.begin_generate() {
            a.push(intent);
        }
    }
    a
}
