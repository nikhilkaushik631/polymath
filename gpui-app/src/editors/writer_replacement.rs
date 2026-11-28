//! Original Save / Don't Save / Cancel guard for Mailings actions that replace a document.
use super::{EditorView, Engine};
use gpui::{Context, PromptLevel, Window};
use serde_json::{Value, json};

#[derive(Clone)]
pub(super) struct PendingWriterAction {
    command: &'static str,
    params: Value,
    document: u64,
    revision: u64,
}
impl PendingWriterAction {
    fn new(command: &'static str, params: Value, session: &wordcraft_engine::Session) -> Self {
        Self {
            command,
            params,
            document: session.document_id(),
            revision: session.rev(),
        }
    }
    fn current(&self, session: &wordcraft_engine::Session) -> bool {
        self.document == session.document_id() && self.revision == session.rev()
    }
    /// A rejected/cancelled/export-only/stale save cannot replace the template. This is
    /// deliberately consumed once; a later unrelated save must never resume an old action.
    fn run_after_save(
        self,
        session: &mut wordcraft_engine::Session,
        saved: Result<(u64, bool), String>,
    ) -> Result<Value, String> {
        let (revision, full) = saved?;
        if !full {
            return Err("That format does not keep the whole document. Save in a Word format before continuing.".into());
        }
        if !self.current(session) || revision != self.revision || session.dirty {
            return Err(
                "The document changed while saving. Choose the action again to continue.".into(),
            );
        }
        session
            .run(self.command, &self.params)
            .map_err(|error| error.to_string())
    }
}
impl EditorView {
    pub(super) fn writer_replace_command(
        &mut self,
        command: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.saving {
            self.status =
                "Wait for the current save to finish before replacing this document.".into();
            cx.notify();
            return;
        }
        self.writer_equation_unmark(cx);
        if self.writer_math_mark.is_some() {
            return;
        }
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        if let Some(reason) = editor
            .session
            .registry
            .get(command)
            .and_then(|spec| (spec.enabled)(&editor.session))
        {
            self.status = reason.into();
            cx.notify();
            return;
        }
        if !editor.session.dirty && !self.draft {
            self.command(command, json!({}), cx);
            self.writer_autosave_path = None;
            window.focus(&self.writer_focus);
            return;
        }
        let pending = PendingWriterAction::new(command, json!({}), &editor.session);
        let name = editor
            .session
            .path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Document".into());
        let message = format!("Save changes to {name}?");
        let prompt = window.prompt(
            PromptLevel::Warning,
            &message,
            Some("This action creates a new document in place of the current one."),
            &["Save", "Don't Save", "Cancel"],
            cx,
        );
        cx.spawn(async move|this,cx|{
            let answer=prompt.await;
            let _=this.update(cx,|this,cx|{
                if !matches!(answer,Ok(0)|Ok(1)){return;}
                let current=matches!(&this.engine,Engine::Writer(editor) if pending.current(&editor.session));
                if !current || this.saving {this.status="The document changed or is being saved. Choose the action again to continue.".into();cx.notify();return;}
                if answer==Ok(0){this.writer_after_save=Some(pending);this.save(cx);}
                else {this.command(pending.command,pending.params,cx);this.writer_autosave_path=None;this.writer_popup_refocus=true;}
                cx.notify();
            });
        }).detach();
    }
    pub(super) fn writer_finish_after_save(
        &mut self,
        pending: PendingWriterAction,
        saved: Result<(u64, bool), String>,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &mut self.engine else {
            return;
        };
        match pending.run_after_save(&mut editor.session, saved) {
            Ok(_) => {
                self.status.clear();
                self.writer_autosave_path = None;
                self.page = 0;
                self.writer_popup_refocus = true;
                self.refresh_input(cx);
                self.render_document(cx);
            }
            Err(error) => self.status = error,
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::PendingWriterAction;
    use serde_json::json;
    use wordcraft_engine::{Session, doc::Document};
    fn template() -> Session {
        let mut session = Session::new(Document::from_text("Hello "));
        session
            .run(
                "mailings.recipients",
                &json!({"csv":"First Name\nAda\nAlan"}),
            )
            .unwrap();
        session
            .run("mailings.insertField", &json!({"field":"First Name"}))
            .unwrap();
        session
    }
    #[test]
    fn rejected_partial_and_stale_save_never_replace_the_merge_template() {
        let mut session = template();
        let pending = PendingWriterAction::new("mailings.finish", json!({}), &session);
        let before = serde_json::to_value(&session.doc).unwrap();
        let identity = session.document_id();
        let history = session.undo_depth();
        assert!(
            pending
                .clone()
                .run_after_save(&mut session, Err("Save cancelled".into()))
                .is_err()
        );
        assert_eq!(serde_json::to_value(&session.doc).unwrap(), before);
        assert_eq!(session.document_id(), identity);
        assert_eq!(session.undo_depth(), history);
        let revision = session.rev();
        session.dirty = false;
        assert!(
            pending
                .clone()
                .run_after_save(&mut session, Ok((revision, false)))
                .is_err()
        );
        assert_eq!(session.document_id(), identity);
        session
            .run("text.insert", &json!({"text":"New edit"}))
            .unwrap();
        session.dirty = false;
        let edited = serde_json::to_value(&session.doc).unwrap();
        assert!(
            pending
                .run_after_save(&mut session, Ok((revision, true)))
                .is_err()
        );
        assert_eq!(serde_json::to_value(&session.doc).unwrap(), edited);
        assert_eq!(session.document_id(), identity);
    }
    #[test]
    fn successful_current_save_runs_merge_once_and_creates_an_unsaved_result() {
        let mut session = template();
        let pending = PendingWriterAction::new("mailings.finish", json!({}), &session);
        let identity = session.document_id();
        let revision = session.rev();
        session.dirty = false;
        let result = pending
            .run_after_save(&mut session, Ok((revision, true)))
            .unwrap();
        assert_eq!(result["records"], 2);
        assert_ne!(session.document_id(), identity);
        assert!(session.dirty);
        assert!(session.path.is_none());
        let text = session
            .doc
            .plain_text(wordcraft_engine::doc::StoryRef::Body);
        assert!(text.contains("Ada"));
        assert!(text.contains("Alan"));
    }
}
