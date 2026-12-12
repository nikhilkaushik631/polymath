//! Conservative pre-render surface accounting. This is not a process RSS guarantee.
use crate::{Error, Result};
use resvg::{tiny_skia::Transform, usvg};
const MAX_SURFACE_PIXELS: u64 = 64_000_000;
struct Budget {
    pixels: u64,
    nodes: usize,
    work: u64,
}
impl Budget {
    fn add(&mut self, w: f32, h: f32, copies: u64) -> Result<()> {
        if !w.is_finite() || !h.is_finite() || w < 0. || h < 0. || w > 65536. || h > 65536. {
            return Err(limit());
        }
        let pixels = (w.ceil() as u64)
            .checked_mul(h.ceil() as u64)
            .and_then(|p| p.checked_mul(copies))
            .ok_or_else(limit)?;
        self.pixels = self.pixels.checked_add(pixels).ok_or_else(limit)?;
        if self.pixels > MAX_SURFACE_PIXELS {
            return Err(limit());
        }
        Ok(())
    }
}
fn limit() -> Error {
    Error::new(
        "surface-limit",
        "SVG filters, patterns or isolated groups exceed the bounded render-surface budget. Reduce output size or simplify effects.",
    )
}
pub fn validate(tree: &usvg::Tree, width: u32, height: u32) -> Result<()> {
    let transform = Transform::from_scale(
        width as f32 / tree.size().width(),
        height as f32 / tree.size().height(),
    );
    let mut budget = Budget {
        pixels: 0,
        nodes: 0,
        work: 0,
    };
    budget.add(width as f32, height as f32, 1)?;
    group(tree.root(), transform, &mut budget, 0, width, height)
}
fn pattern(
    p: &usvg::Pattern,
    transform: Transform,
    budget: &mut Budget,
    depth: usize,
    width: u32,
    height: u32,
) -> Result<()> {
    let (sx, sy) = transform.pre_concat(p.transform()).get_scale();
    budget.add(
        (p.rect().width() * sx).round(),
        (p.rect().height() * sy).round(),
        1,
    )?;
    group(
        p.root(),
        Transform::from_scale(sx, sy),
        budget,
        depth + 1,
        width,
        height,
    )
}
fn group(
    g: &usvg::Group,
    parent: Transform,
    budget: &mut Budget,
    depth: usize,
    width: u32,
    height: u32,
) -> Result<()> {
    if depth > 128 {
        return Err(limit());
    }
    let transform = parent.pre_concat(g.transform());
    // All groups are counted even when resvg can draw them without an isolated layer.
    let bbox = g
        .layer_bounding_box()
        .transform(transform)
        .ok_or_else(limit)?;
    budget.add(
        (bbox.width() + 4.).min(width as f32 * 4.),
        (bbox.height() + 4.).min(height as f32 * 4.),
        1,
    )?;
    for filter in g.filters() {
        let r = filter.rect().transform(transform).ok_or_else(limit)?;
        budget.add(
            r.width(),
            r.height(),
            4 + filter.primitives().len() as u64 * 4,
        )?;
        for p in filter.primitives() {
            let r = p.rect().transform(transform).ok_or_else(limit)?;
            budget.add(r.width(), r.height(), 1)?;
            let factor = match p.kind() {
                usvg::filter::Kind::ConvolveMatrix(f) => {
                    u64::from(f.matrix().columns()) * u64::from(f.matrix().rows()) * 4
                }
                usvg::filter::Kind::Turbulence(f) => u64::from(f.num_octaves()).max(1) * 4,
                usvg::filter::Kind::Morphology(f) => {
                    let (sx, sy) = transform.get_scale();
                    ((f.radius_x().get() * sx * 2. + 1.).ceil() as u64)
                        .saturating_mul((f.radius_y().get() * sy * 2. + 1.).ceil() as u64)
                }
                _ => 16,
            };
            let work = (r.width().ceil() as u64)
                .checked_mul(r.height().ceil() as u64)
                .and_then(|n| n.checked_mul(factor))
                .ok_or_else(limit)?;
            budget.work = budget.work.checked_add(work).ok_or_else(limit)?;
            if budget.work > 128_000_000 {
                return Err(Error::new(
                    "filter-work-limit",
                    "SVG effects exceed the estimated filter-work budget. Reduce output size or simplify filters.",
                ));
            }
        }
    }
    for node in g.children() {
        budget.nodes += 1;
        if budget.nodes > 100_000 {
            return Err(limit());
        }
        match node {
            usvg::Node::Group(child) => {
                group(child, transform, budget, depth + 1, width, height)?;
                let mut result = Ok(());
                let child_transform = transform.pre_concat(child.transform());
                node.subroots(|sub| {
                    if result.is_ok() {
                        result = group(sub, child_transform, budget, depth + 1, width, height);
                    }
                });
                result?;
            }
            usvg::Node::Path(path) => {
                if let Some(fill) = path.fill() {
                    if let usvg::Paint::Pattern(p) = fill.paint() {
                        pattern(p, transform, budget, depth, width, height)?;
                    }
                }
                if let Some(stroke) = path.stroke() {
                    if let usvg::Paint::Pattern(p) = stroke.paint() {
                        pattern(p, transform, budget, depth, width, height)?;
                    }
                }
            }
            usvg::Node::Text(text) => group(
                text.flattened(),
                transform,
                budget,
                depth + 1,
                width,
                height,
            )?,
            usvg::Node::Image(_) => {}
        }
    }
    Ok(())
}
