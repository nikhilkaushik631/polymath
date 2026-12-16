//! Paint-only Find results, adapted from DeckCraft 1ccf0828 for Polymath's native canvas.

use deckcraft_engine::cmd::{text, xfrm_of};
use deckcraft_engine::{DocState, TextSel};
use deckcraft_geom::{Affine, Point};
use deckcraft_model::resolve::{self, Ctx};
use deckcraft_model::text::{RunKind, TextBody};
use deckcraft_model::{ShapeKind, Table};
use deckcraft_text::{Pos, TextLayout};

use super::{SlideApp, Tokens, Xf};

pub(super) fn show(app: &SlideApp, painter: &egui::Painter, xf: Xf, tokens: &Tokens) {
    let Some(target) = crate::dialogs::highlighted_target(app) else { return };
    let Some(state) = app.session.active() else { return };
    let Some((layout, to_slide)) = find_frame(state, &target) else { return };
    let (para, start) = target.anchor;
    let (_, end) = target.caret;
    for rect in layout.selection_rects(Pos { para, ch: start }, Pos { para, ch: end }) {
        let points = [Point::new(rect.x0, rect.y0), Point::new(rect.x1, rect.y0), Point::new(rect.x1, rect.y1), Point::new(rect.x0, rect.y1)]
            .map(|point| xf.to_screen(to_slide * point));
        painter.add(egui::Shape::convex_polygon(points.to_vec(), tokens.text_selection, egui::Stroke::new(1.0, tokens.selection)));
    }
}

/// The engine's text frame is safe for top-level, planar text whose rendered layout
/// uses the same character stream as the stored search result.
fn find_frame(state: &DocState, target: &TextSel) -> Option<(TextLayout, Affine)> {
    let shape = state.shapes().iter().find(|s| s.id == target.shape && !s.hidden)?;
    match (&shape.kind, target.cell) {
        (ShapeKind::Shape, None) => {
            let ctx = Ctx::for_slide(&state.doc, state.current_slide()?)?;
            let x = xfrm_of(&state.doc, &state.selection, shape);
            if !x.is_finite() || resolve::body(&ctx, shape).warp.is_some() || deckcraft_render::camera_turn(&ctx, shape, x.w, x.h).is_some() {
                return None;
            }
        }
        (ShapeKind::Table(table), Some(_)) if table_has_fixed_text(table) => {}
        _ => return None,
    }
    let body = text::body_of(state, target)?;
    if !has_fixed_text(body) {
        return None;
    }
    let (para, start) = target.anchor;
    let (_, end) = target.caret;
    let len: usize = body.paragraphs.get(para)?.runs.iter().map(|run| run.char_len()).sum();
    if start >= end || end > len {
        return None;
    }
    text::text_frame(state, target)
}

// Displayed field values can change wrapping and offsets. A table's other
// cells can also change the row geometry through their displayed values.
fn table_has_fixed_text(table: &Table) -> bool {
    table.rows.iter().flat_map(|row| &row.cells).all(|cell| has_fixed_text(&cell.text))
}

fn has_fixed_text(body: &TextBody) -> bool {
    body.paragraphs.iter().flat_map(|para| &para.runs).all(|run| matches!(run.kind, RunKind::Text | RunKind::Break))
}

#[cfg(test)]
mod tests;
