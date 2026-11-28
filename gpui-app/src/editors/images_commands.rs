//! Image analysis commands run on the same bounded, adequately sized native workers as rendering.
use super::*;

impl ImagesView {
    pub(super) fn background_command(
        &mut self,
        command: &'static str,
        params: Value,
        cx: &mut Context<Self>,
    ) {
        if self.importing || self.processing {
            return;
        }
        self.end_slider(cx);
        self.processing = true;
        let catalog = self.editor.session.catalog.clone();
        let selection = self.editor.session.selection.clone();
        let active_mask = self.editor.session.active_mask;
        let active_spot = self.editor.session.active_spot;
        self.status = match command {
            "develop.auto" => "Adjusting photo…",
            "spot.findDust" => "Finding dust spots…",
            "spot.refreshSource" => "Finding a source…",
            _ => "Processing photo…",
        }
        .into();
        let task = ImagesEditor::work(move || {
            let mut session = ImagesEditor::native_session();
            if command.starts_with("mask.") && std::env::var_os("POLYMATH_GPUI_NO_PREFS").is_none()
            {
                session = session.with_default_sam3_model();
            }
            session.catalog = catalog;
            session.selection = selection;
            session.active_mask = active_mask;
            session.active_spot = active_spot;
            let response = session
                .execute(command, &params)
                .map_err(|e| e.to_string())?;
            Ok((
                session.catalog,
                session.selection,
                session.undo,
                session.active_mask,
                session.active_spot,
                response,
            ))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.processing = false;
                match result {
                    Ok((catalog, selection, undo, active_mask, active_spot, response)) => {
                        this.editor.session.catalog = catalog;
                        this.editor.session.selection = selection;
                        if !undo.is_empty() {
                            this.editor.session.redo.clear();
                        }
                        this.editor.session.undo.extend(undo);
                        this.editor.session.active_mask = active_mask;
                        this.editor.session.active_spot = active_spot;
                        if matches!(command, "mask.add" | "mask.addComponent") {
                            this.masking.describe = None;
                            if let Some(mid) = active_mask {
                                let component = this
                                    .editor
                                    .session
                                    .active()
                                    .and_then(|id| this.editor.session.develop_of(id))
                                    .and_then(|settings| {
                                        settings
                                            .masks
                                            .iter()
                                            .find(|mask| mask.id == mid)
                                            .map(|mask| mask.components.len().saturating_sub(1))
                                    })
                                    .unwrap_or(0);
                                this.select_mask_component(mid, component, cx);
                            }
                        }
                        this.thumbnails.clear();
                        this.thumbnail_failed.clear();
                        this.status = if command == "spot.findDust" {
                            match response["added"].as_u64().unwrap_or(0) {
                                0 => "No dust spots found".into(),
                                count => format!("Healed {count} dust spot(s)"),
                            }
                        } else {
                            String::new()
                        };
                        this.refresh(cx);
                    }
                    Err(error) => this.status = error,
                }
                this.process_pending_open(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
