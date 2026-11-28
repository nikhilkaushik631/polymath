//! Original Writer canvas hyperlink hit testing and explicit modifier-click navigation.
use super::{EditorView, Engine};
use gpui::{Context, Pixels, Point};
use serde_json::json;
use wordcraft_engine::doc::{PartKind, Pos, StoryRef};

fn follows_external_link(url: &str) -> bool {
    url.split_once(':').is_some_and(|(scheme, _)| {
        ["http", "https", "mailto"]
            .iter()
            .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
    })
}

impl EditorView {
    pub(super) fn writer_follow_link(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Engine::Writer(editor) = &self.engine else {
            return false;
        };
        if editor.session.view.draw.mode != wordcraft_engine::cmd::draw::DrawMode::Select {
            return false;
        }
        let Some(layout) = &self.writer_layout else {
            return false;
        };
        let Some(page) = layout.pages.get(self.page) else {
            return false;
        };
        let bounds = self.writer_bounds.get();
        let scale = f32::from(bounds.size.width) / page.w;
        if !scale.is_finite() || scale <= 0.0 {
            return false;
        }
        let x = f32::from(position.x - bounds.left()) / scale;
        let y = f32::from(position.y - bounds.top()) / scale;
        let story = match editor.session.sel.focus.story {
            StoryRef::Part(id)
                if editor.session.doc.parts.get(&id).is_some_and(|part| {
                    matches!(part.kind, PartKind::Header | PartKind::Footer)
                }) =>
            {
                StoryRef::Part(id)
            }
            _ => layout.story_at(self.page, x, y).unwrap_or(StoryRef::Body),
        };
        let Some(pos) = layout.hit(self.page, x, y, story) else {
            return false;
        };
        let doc = &editor.session.doc;
        let Some(para) = doc.para_at(&pos) else {
            return false;
        };
        // Hit testing snaps beside text. Require the pointer to lie on the
        // linked character itself, exactly as the original canvas does.
        let link = [
            (pos.off, para.next_boundary(pos.off)),
            (para.prev_boundary(pos.off), pos.off),
        ]
        .into_iter()
        .filter(|(a, b)| a < b)
        .find_map(|(a, b)| {
            let link = para.props_of_char(a).link.clone()?;
            let from = Pos {
                off: a,
                ..pos.clone()
            };
            let to = Pos {
                off: b,
                ..pos.clone()
            };
            layout
                .selection_rects(doc, &from, &to, self.page)
                .into_iter()
                .any(|(page, rect)| {
                    page == self.page
                        && x >= rect.x
                        && y >= rect.y
                        && x <= rect.x + rect.w
                        && y <= rect.y + rect.h
                })
                .then_some(link)
        });
        let Some(link) = link else {
            return false;
        };
        if let Some(bookmark) = link.strip_prefix('#') {
            self.command("edit.goto", json!({"bookmark": bookmark}), cx);
        } else if follows_external_link(&link) {
            cx.open_url(&link);
        } else {
            self.status = "Only web (http, https) and email (mailto) links can be followed".into();
            cx.notify();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::follows_external_link;

    #[test]
    fn explicit_hyperlink_following_matches_original_scheme_allowlist() {
        for url in [
            "https://example.com",
            "HTTP://example.com",
            "mailto:reader@example.com",
        ] {
            assert!(follows_external_link(url));
        }
        for url in [
            "file:///tmp/example",
            "javascript:alert(1)",
            "custom:open",
            "#bookmark",
            "example.com",
        ] {
            assert!(!follows_external_link(url));
        }
    }
}
