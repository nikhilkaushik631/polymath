//! Physical page measurements from the working object graph, without layout fallbacks.

use pdfcraft_cos::{Document as CosDocument, Object};
use pdfcraft_model::Page;
use pdfcraft_render::PageInfo;

/// Read-only geometry of one physical page. Coordinates remain in unrotated user space;
/// sizes are physical points, including UserUnit and clockwise rotation.
#[derive(Clone, Debug, PartialEq)]
pub struct PageGeometry {
    pub physical_page: usize,
    pub label: String,
    pub rotation: Option<u16>,
    pub user_unit: Option<f64>,
    /// Resolved, declared coordinates, before normalization or intersection. May be inherited.
    pub raw_media_box: Option<[f64; 4]>,
    pub raw_crop_box: Option<[f64; 4]>,
    /// Normalized effective paper and visible region; CropBox is clipped to MediaBox.
    pub media_box: Option<[f64; 4]>,
    pub crop_box: Option<[f64; 4]>,
    pub paper_points: Option<[f64; 2]>,
    pub visible_points: Option<[f64; 2]>,
    pub crop_defaulted: bool,
    /// Measurements are unavailable when required geometry was invalid, substituted or mismatched.
    pub unavailable_reason: Option<&'static str>,
}

impl PageGeometry {
    fn unavailable(index: usize, info: &PageInfo, reason: &'static str) -> Self {
        Self {
            physical_page: index + 1,
            label: info.label.clone(),
            rotation: None,
            user_unit: None,
            raw_media_box: None,
            raw_crop_box: None,
            media_box: None,
            crop_box: None,
            paper_points: None,
            visible_points: None,
            crop_defaulted: false,
            unavailable_reason: Some(reason),
        }
    }
}

/// Keep one row for every displayed page even if the editable object tree cannot be read.
pub(super) fn unavailable(infos: &[PageInfo], reason: &'static str) -> Vec<PageGeometry> {
    infos.iter().enumerate().map(|(i, info)| PageGeometry::unavailable(i, info, reason)).collect()
}

pub(super) fn inspect(doc: &CosDocument, infos: &[PageInfo]) -> Vec<PageGeometry> {
    let pages = pdfcraft_model::pages(doc);
    if pages.len() != infos.len() {
        return unavailable(infos, "Page geometry is unavailable: the page trees do not match.");
    }
    pages.iter().zip(infos).enumerate().map(|(i, (page, info))| measure(doc, page, i, info)).collect()
}

fn coordinates(doc: &CosDocument, object: Option<&Object>) -> Option<[f64; 4]> {
    let object = doc.resolve(object?);
    let array = object.as_array()?;
    let [a, b, c, d] = array.as_slice() else { return None };
    let values = [doc.resolve(a).as_f64()?, doc.resolve(b).as_f64()?, doc.resolve(c).as_f64()?, doc.resolve(d).as_f64()?];
    values.iter().all(|n| n.is_finite()).then_some(values)
}

fn normalized(raw: [f64; 4]) -> Option<[f64; 4]> {
    let result = [raw[0].min(raw[2]), raw[1].min(raw[3]), raw[0].max(raw[2]), raw[1].max(raw[3])];
    usable_box(result).then_some(result)
}

fn usable_box(rect: [f64; 4]) -> bool {
    // Match the renderer's near-zero geometry threshold, but report unavailable instead of Letter.
    [rect[2] - rect[0], rect[3] - rect[1]].iter().all(|side| side.is_finite() && *side > 1.0 / 4096.0)
}

fn physical_size(rect: [f64; 4], unit: f64, rotation: u16) -> Option<[f64; 2]> {
    let mut size = [(rect[2] - rect[0]) * unit, (rect[3] - rect[1]) * unit];
    // The inspector uses a placeholder for displayed sides below one point or outside f32.
    if !size.iter().all(|side| side.is_finite() && *side >= 1.0 && *side <= f64::from(f32::MAX)) {
        return None;
    }
    if rotation == 90 || rotation == 270 {
        size.swap(0, 1);
    }
    Some(size)
}

fn measure(doc: &CosDocument, page: &Page, index: usize, info: &PageInfo) -> PageGeometry {
    let mut out = PageGeometry::unavailable(index, info, "Invalid or missing MediaBox; physical dimensions are unavailable.");
    out.raw_media_box = coordinates(doc, page.dict.get(b"MediaBox"));
    out.raw_crop_box = coordinates(doc, page.dict.get(b"CropBox"));
    let Some(media) = out.raw_media_box.and_then(normalized) else { return out };
    out.media_box = Some(media);
    out.crop_defaulted = page.dict.get(b"CropBox").is_none_or(|o| matches!(o, Object::Null));
    let crop = if out.crop_defaulted {
        media
    } else {
        let Some(crop) = out.raw_crop_box.and_then(normalized) else {
            out.unavailable_reason = Some("Invalid CropBox; physical dimensions are unavailable.");
            return out;
        };
        let crop = [crop[0].max(media[0]), crop[1].max(media[1]), crop[2].min(media[2]), crop[3].min(media[3])];
        if !usable_box(crop) {
            out.unavailable_reason = Some("CropBox has no usable intersection with MediaBox; physical dimensions are unavailable.");
            return out;
        }
        crop
    };
    out.crop_box = Some(crop);
    let unit = match page.dict.get(b"UserUnit") {
        None | Some(Object::Null) => Some(1.0),
        Some(o) => doc.resolve(o).as_f64().filter(|u| u.is_finite() && (1.0..=pdfcraft_model::MAX_USER_UNIT).contains(u)),
    };
    out.user_unit = unit;
    let Some(unit) = unit else {
        out.unavailable_reason = Some("Invalid or substituted UserUnit; physical dimensions are unavailable.");
        return out;
    };
    let rotation = match page.dict.get(b"Rotate") {
        None | Some(Object::Null) => Some(0),
        Some(o) => doc.resolve(o).as_int().filter(|r| r.rem_euclid(90) == 0).map(|r| r.rem_euclid(360) as u16),
    };
    out.rotation = rotation;
    let Some(rotation) = rotation else {
        out.unavailable_reason = Some("Invalid page rotation; physical dimensions are unavailable.");
        return out;
    };
    let (Some(paper), Some(visible)) = (physical_size(media, unit, rotation), physical_size(crop, unit, rotation)) else {
        out.unavailable_reason = Some("Page size requires a display fallback; physical dimensions are unavailable.");
        return out;
    };
    let renderer_size = [f64::from(info.width), f64::from(info.height)];
    if rotation != info.rotation
        || !visible.iter().zip(renderer_size).all(|(expected, actual)| actual.is_finite() && (expected - actual).abs() <= expected.abs() * 1.0e-5)
    {
        out.unavailable_reason = Some("Displayed and inspected geometry do not match; physical dimensions are unavailable.");
        return out;
    }
    out.paper_points = Some(paper);
    out.visible_points = Some(visible);
    out.unavailable_reason = None;
    out
}

#[cfg(test)]
mod tests;
