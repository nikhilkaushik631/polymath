//! Renderer settings shared by the active Writer page and its surrounding pages.
//! Matches ui-egui/canvas.rs: non-body editing dims the body, except body text boxes.
use wordcraft_engine::{
    ViewState,
    doc::{Document, PartKind, Pos, StoryRef},
    layout::DocLayout,
    render::RenderOptions,
};

pub(super) fn options(
    doc: &Document,
    layout: &DocLayout,
    focus: &Pos,
    page: usize,
    view: &ViewState,
) -> RenderOptions {
    let kind = |story| match story {
        StoryRef::Part(id) => doc.parts.get(&id).map(|part| part.kind),
        StoryRef::Body => None,
    };
    let dim_body = match focus.story {
        StoryRef::Body => false,
        StoryRef::Part(id) if kind(focus.story) == Some(PartKind::TextBox) => {
            let host = layout
                .text_box(id, page)
                .map(|object| object.story)
                .unwrap_or(focus.story);
            matches!(kind(host), Some(PartKind::Header | PartKind::Footer))
        }
        StoryRef::Part(_) => true,
    };
    let mut options = RenderOptions::default();
    options.text_darkening = cfg!(target_os = "macos");
    options.display.marks = view.marks;
    options.display.placeholders = true;
    options.display.markup = view.show_markup;
    options.display.hide_ink = view.hide_ink;
    options.display.dim_header = !dim_body;
    options.display.dim_body = dim_body;
    options.dark = view.dark_mode;
    options
}

#[cfg(test)]
mod tests {
    use super::options;
    use serde_json::json;
    use wordcraft_engine::{Session, doc::Document};
    #[test]
    fn header_editing_switches_the_dimmed_story_and_close_restores_body_ink() {
        let mut session = Session::new(Document::from_text("Body proof"));
        session
            .run("insert.header", &json!({"text":"Header proof"}))
            .unwrap();
        let layout = session.layout();
        let opts = options(
            &session.doc,
            &layout,
            &session.sel.focus,
            session.page_hint,
            &session.view,
        );
        assert!(opts.display.dim_body);
        assert!(!opts.display.dim_header);
        session.run("insert.closeHeader", &json!({})).unwrap();
        let layout = session.layout();
        let opts = options(
            &session.doc,
            &layout,
            &session.sel.focus,
            session.page_hint,
            &session.view,
        );
        assert!(!opts.display.dim_body);
        assert!(opts.display.dim_header);
    }
}
