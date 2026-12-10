//! Front/back scanning uses the Combine list, but never silently skips a source.

use craft::host::queue::Priority;
use pdfcraft_engine::interleave::{MAX_INTERLEAVE_SOURCE_BYTES, interleave_plan, interleave_selection};

use super::files::CombineFile;
use super::parts::title_of;
use crate::PdfCraftApp;

impl PdfCraftApp {
    pub(crate) fn open_interleave_tab(&mut self) {
        self.open_combine_tab();
        self.combine_tab.interleave = true;
    }

    /// Physical source/page pairs, also used for the visible order preview. Reject bad inputs
    /// before the button is enabled; execution repeats validation on its immutable snapshots.
    pub(crate) fn interleave_preview(&self) -> Result<Vec<(usize, usize)>, String> {
        let [fronts, backs] = self.combine_draft.as_slice() else {
            return Err(tl!("Add exactly two files: fronts first, backs second.").into());
        };
        let selection = |file: &CombineFile| {
            if pdfcraft_engine::source_kind(&file.name, &file.source) != Some(pdfcraft_engine::SourceKind::Pdf) {
                return Err(tl!("Interleaving accepts PDF files only. Remove this file and add a PDF.").into());
            }
            if file.bytes.len() > MAX_INTERLEAVE_SOURCE_BYTES {
                return Err(tl!("Each source must be 128 MiB or smaller.").to_string());
            }
            if file.lock.is_some() {
                return Err(tl!("Unlock both sources before interleaving.").to_string());
            }
            if let Some(problem) = &file.problem {
                return Err(crate::i18n::fmt(tl!("Check {name}: {why}"), &[("name", &file.name), ("why", problem)]));
            }
            interleave_selection(file.pages, Some(file.range.as_str())).map_err(|e| e.to_string())
        };
        interleave_plan(&selection(fronts)?, &selection(backs)?, self.combine_tab.interleave_options).map_err(|e| e.to_string())
    }

    /// Bounded summary; the full list is never copied into a tooltip or control response.
    pub(crate) fn interleave_order_label(&self) -> Result<String, String> {
        let plan = self.interleave_preview()?;
        let mut parts: Vec<String> = plan
            .iter()
            .take(12)
            .map(|(source, page)| {
                let role = if *source == 0 { tl!("Front") } else { tl!("Back") };
                format!("{role} {}", page + 1)
            })
            .collect();
        if plan.len() > parts.len() {
            parts.push(crate::i18n::fmt(tl!("… {n} pages total"), &[("n", &plan.len().to_string())]));
        }
        Ok(parts.join(" → "))
    }

    pub(crate) fn interleave_staged(&mut self) {
        if self.combine_tab.interleave_running.is_some() {
            return;
        }
        if let Err(error) = self.interleave_preview() {
            self.notify(error);
            return;
        }
        let [fronts, backs] = self.combine_draft.as_slice() else { return };
        let source = |file: &CombineFile| (title_of(&file.name).to_string(), file.bytes.clone(), Some(file.range.clone()));
        let sources = [source(fronts), source(backs)];
        // Secrets stay in the job, never in a control response or the output document.
        let secrets = [fronts.password.clone(), backs.password.clone()];
        let options = self.combine_tab.interleave_options;
        self.combine_tab.revision = self.combine_tab.revision.wrapping_add(1);
        let revision = self.combine_tab.revision;
        self.combine_tab.interleave_running = Some(revision);
        self.interleave_jobs.submit(revision, Priority::VISIBLE, move |cancel| {
            if cancel.is_cancelled() {
                return Err(tl!("Interleaving cancelled").into());
            }
            let passwords = [secrets[0].as_ref().map(|s| s.expose()), secrets[1].as_ref().map(|s| s.expose())];
            pdfcraft_engine::Session::new()
                .interleave_reporting_while(&sources, &passwords, options, pdfcraft_engine::FieldConflicts::Rename, || !cancel.is_cancelled())
                .map_err(|error| error.to_string())
        });
    }

    /// Cancelling discards output; a PDF operation already in progress can finish in the worker.
    pub(crate) fn cancel_interleave(&mut self) {
        self.interleave_jobs.reprioritize(|_, _| None);
        self.combine_tab.interleave_running = None;
    }

    pub(crate) fn poll_interleave(&mut self, ctx: &egui::Context) {
        #[cfg(target_arch = "wasm32")]
        self.interleave_jobs.run_inline(1);
        while let Some(done) = self.interleave_jobs.try_recv() {
            if self.combine_tab.interleave_running != Some(done.key) {
                continue;
            }
            self.combine_tab.interleave_running = None;
            if !self.combine_tab.open || self.combine_tab.revision != done.key {
                self.notify(tl!("The source list changed. Review it and interleave again."));
                continue;
            }
            match done.result {
                Ok(combined) => {
                    let renamed = combined.renamed_fields.len();
                    self.close_combine_tab(ctx);
                    let message = if renamed == 0 {
                        tl!("Interleaved fronts and backs. Original files are unchanged.").to_string()
                    } else {
                        crate::i18n::fmt(
                            tl!("Interleaved fronts and backs; renamed {n} conflicting form fields. Original files are unchanged."),
                            &[("n", &renamed.to_string())],
                        )
                    };
                    self.open_created("Interleaved.pdf", combined.bytes, &message);
                }
                Err(error) => self.notify_fmt("Couldn't interleave files: {e}", &[("e", &error)]),
            }
        }
    }
}

/// Read at most the interleave limit plus one sentinel byte, even if a file grows after stat.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_source(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let validate = |metadata: std::fs::Metadata| -> std::io::Result<()> {
        if !metadata.is_file() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "Interleave sources must be regular PDF files"));
        }
        if metadata.len() > MAX_INTERLEAVE_SOURCE_BYTES as u64 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Interleave sources must be 128 MiB or smaller"));
        }
        Ok(())
    };
    validate(std::fs::metadata(path)?)?;
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        let descriptor = open(path, OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK, Mode::empty())?;
        std::fs::File::from(descriptor)
    };
    #[cfg(not(unix))]
    let file = std::fs::File::open(path)?;
    validate(file.metadata()?)?;
    let mut bytes = Vec::new();
    file.take(MAX_INTERLEAVE_SOURCE_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_INTERLEAVE_SOURCE_BYTES {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Interleave sources must be 128 MiB or smaller"));
    }
    Ok(bytes)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use craft::host::{Host, ManualJobs};
    use std::sync::Arc;

    fn prepared(fronts: usize, backs: usize) -> (PdfCraftApp, Arc<ManualJobs>) {
        let jobs = Arc::new(ManualJobs::new());
        let host = Arc::new(Host::builder(crate::APP_INFO).jobs(jobs.clone()).build());
        let mut app = PdfCraftApp::for_unit_tests_on(host);
        let session = pdfcraft_engine::Session::new();
        let a = session.create_blank(200.0, 300.0, fronts).unwrap();
        let b = session.create_blank(200.0, 300.0, backs).unwrap();
        app.stage_combine(vec![("fronts.pdf".into(), (*a).clone()), ("backs.pdf".into(), (*b).clone())]);
        app.open_interleave_tab();
        (app, jobs)
    }

    #[test]
    fn interleave_preview_uses_roles_ranges_and_reverse_backs() {
        let (mut app, _) = prepared(3, 3);
        assert!(app.combine_showing());
        assert_eq!(app.interleave_preview().unwrap(), [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)]);
        app.combine_tab.interleave_options.reverse_back = true;
        app.combine_draft[0].range = "1,3".into();
        app.combine_draft[1].range = "2,3".into();
        assert_eq!(app.interleave_preview().unwrap(), [(0, 0), (1, 2), (0, 2), (1, 1)]);
        assert_eq!(app.interleave_order_label().unwrap(), "Front 1 → Back 3 → Front 3 → Back 2");
    }

    #[test]
    fn interleave_rejects_unequal_or_extra_sources_without_silently_skipping() {
        let (mut app, jobs) = prepared(3, 2);
        app.interleave_staged();
        assert!(app.combine_tab.interleave_running.is_none());
        assert_eq!(jobs.waiting(), 0);
        app.combine_tab.interleave_options.append_remainder = true;
        assert_eq!(app.interleave_preview().unwrap(), [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)]);
        app.stage_combine(vec![("bad.pdf".into(), b"not a pdf".to_vec())]);
        assert!(app.interleave_preview().unwrap_err().contains("exactly two"));
        app.interleave_staged();
        assert_eq!(jobs.waiting(), 0);
        assert!(app.views.is_empty());
        assert_eq!(app.combine_draft.len(), 3);
    }

    #[test]
    fn interleave_job_opens_new_unsaved_document_and_preserves_source_bytes() {
        let (mut app, jobs) = prepared(3, 3);
        let source = app.combine_draft.iter().map(|f| f.bytes.clone()).collect::<Vec<_>>();
        let original = source.iter().map(|b| (**b).clone()).collect::<Vec<_>>();
        app.interleave_staged();
        assert!(app.combine_tab.interleave_running.is_some());
        assert!(app.views.is_empty(), "execution is asynchronous");
        jobs.run_all();
        app.poll_interleave(&egui::Context::default());
        assert!(!app.combine_tab.open);
        assert_eq!(app.views.len(), 1);
        let doc = app.session.get(app.views[0].id).unwrap();
        assert_eq!(doc.name, "Interleaved.pdf");
        assert_eq!(doc.info.pages.len(), 6);
        assert!(doc.dirty && doc.path.is_none());
        for (before, after) in original.iter().zip(source) {
            assert_eq!(before.as_slice(), after.as_slice());
        }
    }

    #[test]
    fn interleave_cancel_and_close_never_open_a_late_result() {
        let (mut app, jobs) = prepared(2, 2);
        app.interleave_staged();
        app.cancel_interleave();
        jobs.run_all();
        app.poll_interleave(&egui::Context::default());
        assert!(app.views.is_empty());
        assert_eq!(app.combine_draft.len(), 2);
        app.interleave_staged();
        jobs.run_all();
        app.close_combine_tab(&egui::Context::default());
        app.poll_interleave(&egui::Context::default());
        assert!(app.views.is_empty(), "already-completed output is discarded after closing");
    }

    #[test]
    fn interleave_changed_source_list_rejects_stale_job_results() {
        let (mut app, jobs) = prepared(2, 2);
        app.interleave_staged();
        jobs.run_all();
        app.stage_combine(vec![("other.pdf".into(), (*app.combine_draft[0].bytes).clone())]);
        app.poll_interleave(&egui::Context::default());
        assert!(app.views.is_empty());
        assert_eq!(app.combine_draft.len(), 3);
        assert!(app.combine_tab.interleave_running.is_none());
    }

    #[test]
    fn interleave_options_are_typed_and_cannot_change_during_a_job() {
        let (mut app, _) = prepared(2, 2);
        let ctx = egui::Context::default();
        assert!(app.set_option(&ctx, "combine-reverse-back", "yes").is_err());
        app.set_option(&ctx, "combine-reverse-back", "true").unwrap();
        assert!(app.combine_tab.interleave_options.reverse_back);
        app.interleave_staged();
        assert!(app.set_option(&ctx, "combine-reverse-back", "false").is_err());
        assert!(app.combine_tab.interleave_options.reverse_back);
        app.cancel_interleave();
        app.set_option(&ctx, "combine-interleave", "false").unwrap();
        assert!(!app.combine_tab.interleave);
    }

    #[test]
    fn interleave_preview_bounds_large_counts_and_repeated_ranges() {
        let (mut app, _) = prepared(2, 2);
        app.combine_draft[0].pages = usize::MAX;
        assert!(app.interleave_preview().is_err());
        app.combine_draft[0].pages = 10_000;
        app.combine_draft[0].range = "1-10000,1-10000".into();
        assert!(app.interleave_preview().is_err());
        app.combine_draft[0].range = "1,".repeat(3000);
        assert!(app.interleave_preview().is_err());
    }

    #[test]
    fn interleave_does_not_convert_text_added_in_scan_mode() {
        let mut app = PdfCraftApp::for_unit_tests();
        app.open_interleave_tab();
        app.stage_combine(vec![("notes.txt".into(), b"keep this as text".to_vec())]);
        let source = &app.combine_draft[0];
        assert_eq!(source.pages, 0);
        assert_eq!(source.bytes.as_slice(), b"keep this as text");
        assert!(source.problem.as_deref().unwrap().contains("PDF files only"));
    }

    #[cfg(unix)]
    #[test]
    fn interleave_native_read_refuses_special_and_oversized_files() {
        let dir = std::env::temp_dir().join(format!("polymath-interleave-reader-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        struct RemoveDir(std::path::PathBuf);
        impl Drop for RemoveDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = RemoveDir(dir.clone());
        let fifo = dir.join("pipe.pdf");
        assert!(std::process::Command::new("mkfifo").arg(&fifo).status().unwrap().success());
        assert!(read_source(&fifo).unwrap_err().to_string().contains("regular PDF files"));
        let sparse = dir.join("large.pdf");
        std::fs::File::create(&sparse).unwrap().set_len(MAX_INTERLEAVE_SOURCE_BYTES as u64 + 1).unwrap();
        assert!(read_source(&sparse).unwrap_err().to_string().contains("128 MiB"));
        assert!(read_source(&dir).is_err());
        let small = dir.join("small.pdf");
        std::fs::write(&small, b"%PDF-1.7").unwrap();
        assert_eq!(read_source(&small).unwrap(), b"%PDF-1.7");
    }
}
