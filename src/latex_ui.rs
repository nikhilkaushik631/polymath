//! LaTeX source actions and asynchronous PDF preview handoff.
use crate::{
    Polymath, Workspace, latex,
    reader_tabs::{Preview, TabId},
    source_view::{LatexAction, SourceFile},
};
use serde_json::{Value, json};
use std::path::Path;

impl Polymath {
    fn for_each_source(&mut self, mut visit: impl FnMut(&mut SourceFile)) {
        if let Some(source) = &mut self.source {
            visit(source);
        }
        for slot in &mut self.inactive_reader_previews {
            if let Preview::Source(source) = &mut slot.preview {
                visit(source);
            }
        }
    }

    fn latex_report(&mut self, path: &str, message: &str, log: &str) {
        self.for_each_source(|source| {
            if source.path == path
                && let Some(state) = &mut source.latex
            {
                state.message = message.to_owned();
                // Compiler diagnostics are bounded by the worker; also cap presentation.
                state.log = log.chars().take(64 * 1024).collect();
            }
        });
    }

    pub(crate) fn start_latex(&mut self, path: &str, ctx: &egui::Context) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        latex::ensure_local_source(Path::new(path))?;
        if !latex::is_source(Path::new(path)) {
            return Err("Choose a .tex, .latex or .ltx source file.".into());
        }
        if self.latex.running() {
            return Err(
                "A LaTeX file is already compiling. Cancel it or wait for it to finish.".into(),
            );
        }
        // Compilation uses the saved file. Refresh its read-only display so it does
        // not show an obsolete source next to the newly generated PDF.
        let mut refreshed = Some(SourceFile::load(Path::new(path))?);
        self.for_each_source(|source| {
            if source.path == path
                && let Some(mut replacement) = refreshed.take()
            {
                replacement.query = source.query.clone();
                replacement.toolbar_in_tab = source.toolbar_in_tab;
                replacement.latex = source.latex.take();
                *source = replacement;
            }
        });
        self.latex.start(Path::new(path), ctx)?;
        self.latex_ready = None;
        self.latex_report(path, "Compiling the saved source…", "");
        ctx.request_repaint();
        Ok(())
    }

    pub(crate) fn latex_inspect(&self) -> Value {
        json!({
            "compiler": self.latex.inspect(),
            "readySource": self.latex_ready.as_ref().map(|result| &result.source),
            "previews": self.latex_previews.iter().map(|(id, source)| {
                json!({"id": TabId::Pdf(*id).key(), "source": source})
            }).collect::<Vec<_>>()
        })
    }

    pub(crate) fn show_latex_pdf(&mut self, path: &str, ctx: &egui::Context) -> Result<(), String> {
        if self
            .latex_ready
            .as_ref()
            .is_some_and(|result| result.source == Path::new(path))
        {
            if let Some(result) = self.latex_ready.take() {
                return self.open_latex_pdf(result, ctx);
            }
        }
        let id = self
            .latex_previews
            .iter()
            .find_map(|(id, source)| (source == path).then_some(*id))
            .ok_or("Compile the source to create a PDF preview.")?;
        let source = self.find_reader_tab_by_path(path);
        if !self.mobile.enabled && ctx.content_rect().width() >= 760.0 && source.is_some() {
            if let Some(source) = source {
                self.select_reader_tab(source, ctx);
                self.set_reader_secondary_tab(Some(TabId::Pdf(id)), ctx);
                self.reader.activate_in_host(ctx);
            }
        } else {
            self.select_reader_tab(TabId::Pdf(id), ctx);
        }
        Ok(())
    }

    pub(crate) fn save_latex_pdf(&mut self, path: &str, ctx: &egui::Context) -> Result<(), String> {
        if self
            .latex_ready
            .as_ref()
            .is_some_and(|result| result.source == Path::new(path))
        {
            self.show_latex_pdf(path, ctx)?;
        }
        let id = self
            .latex_previews
            .iter()
            .find_map(|(id, source)| (source == path).then_some(*id))
            .ok_or("Compile the source to create a PDF before saving.")?;
        if !self.select_reader_tab(TabId::Pdf(id), ctx) {
            return Err("The compiled PDF was closed. Compile the source again.".into());
        }
        // Reader owns its asynchronous native Save As panel and overwrite prompt.
        // Select the actual PDF first so source/split focus cannot redirect saving.
        self.reader.run_command(ctx, "file.save_as");
        ctx.request_repaint();
        Ok(())
    }

    fn open_latex_pdf(
        &mut self,
        result: latex::CompiledPdf,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        let path = result.source.to_string_lossy().into_owned();
        let source_tab = self.find_reader_tab_by_path(&path);
        let old = self
            .latex_previews
            .iter()
            .find_map(|(id, source)| (source == &path).then_some(*id));
        let name = result
            .source
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("LaTeX");
        self.stash_reader_preview(ctx);
        self.reader.host_read_only = true;
        self.reader.host_tabs = true;
        if let Err(error) =
            self.reader
                .open_bytes(ctx, &format!("{name} · compiled.pdf"), None, result.pdf)
        {
            if let Some(source) = source_tab {
                self.select_reader_tab(source, ctx);
            }
            return Err(error);
        }
        let (index, id) = self
            .reader
            .active_ids()
            .ok_or("The compiled PDF did not open.")?;
        // LaTeX packages such as hyperref can request Bookmarks in /PageMode.
        // In a split preview that pane consumes most of the page's width. Start
        // this result with the canvas available, without changing the persisted
        // preference governing how unrelated PDFs open their panels.
        let panels_closed = self.reader.right_panel_closed;
        let comments_closed = self.reader.comments_panel_closed;
        self.reader.choose_right_panel(None);
        self.reader.right_panel_closed = panels_closed;
        self.reader.comments_panel_closed = comments_closed;
        self.reader.set_left_open(false);
        if let Some(view) = self.reader.views.get_mut(index) {
            view.view.fit = craft::pages::Fit::Page;
        }
        // Only replace an older clean preview. A user may have deliberately edited
        // a prior result in PDF Tools; such work gets its own independent tab.
        if let Some(old) = old {
            self.latex_previews.remove(&old);
            if self.reader.session.get(old).is_some_and(|doc| !doc.dirty)
                && let Some(index) = self.reader.views.iter().position(|view| view.id == old)
            {
                self.reader.close_tab(index);
            }
        }
        self.latex_previews.insert(id, path.clone());
        self.sync_reader_tabs();
        self.select_reader_tab(TabId::Pdf(id), ctx);
        if !self.mobile.enabled && ctx.content_rect().width() >= 760.0 {
            if let Some(source) = source_tab {
                self.select_reader_tab(source, ctx);
                self.set_reader_secondary_tab(Some(TabId::Pdf(id)), ctx);
                self.reader.activate_in_host(ctx);
            }
        }
        self.latex_report(
            &path,
            "PDF ready. Recompile after saving source changes.",
            &result.log,
        );
        ctx.request_repaint();
        Ok(())
    }

    pub(crate) fn poll_latex(&mut self, ctx: &egui::Context) {
        let mut action = None;
        self.for_each_source(|source| {
            if let Some(state) = &mut source.latex
                && let Some(request) = state.action.take()
            {
                action = Some((source.path.clone(), request));
            }
        });
        if let Some((path, action)) = action {
            let result = match action {
                LatexAction::Compile => self.start_latex(&path, ctx),
                LatexAction::Cancel => {
                    self.latex.cancel();
                    self.latex_report(&path, "Cancelling…", "");
                    Ok(())
                }
                LatexAction::Preview => self.show_latex_pdf(&path, ctx),
                LatexAction::SavePdf => self.save_latex_pdf(&path, ctx),
            };
            if let Err(error) = result {
                self.latex_report(
                    &path,
                    "Could not complete the LaTeX action. See compiler output.",
                    &error,
                );
            }
        }
        let path = self
            .latex
            .source_path()
            .map(|path| path.to_string_lossy().into_owned());
        if let Some(result) = self.latex.poll() {
            match result {
                Ok(result) => {
                    let source = result.source.to_string_lossy().into_owned();
                    self.latex_report(
                        &source,
                        "PDF ready. Choose Show PDF to view it.",
                        &result.log,
                    );
                    let source_still_active = self.active == Workspace::Reader
                        && self.source.as_ref().is_some_and(|file| file.path == source);
                    self.latex_ready = Some(result);
                    if source_still_active && let Err(error) = self.show_latex_pdf(&source, ctx) {
                        self.latex_report(
                            &source,
                            "The PDF could not be opened. See compiler output.",
                            &error,
                        );
                    }
                }
                Err(error) => {
                    if let Some(path) = &path {
                        self.latex_report(
                            path,
                            "Compilation stopped. See compiler output.",
                            &error,
                        );
                    }
                }
            }
        }
        let running = self.latex.running();
        let ready = self
            .latex_ready
            .as_ref()
            .map(|result| result.source.to_string_lossy().into_owned());
        let previews: Vec<_> = self.latex_previews.values().cloned().collect();
        self.for_each_source(|source| {
            if let Some(state) = &mut source.latex {
                state.running = running && path.as_deref() == Some(&source.path);
                state.blocked = running && !state.running;
                state.preview_ready =
                    ready.as_deref() == Some(&source.path) || previews.contains(&source.path);
            }
        });
        if running {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }
}
