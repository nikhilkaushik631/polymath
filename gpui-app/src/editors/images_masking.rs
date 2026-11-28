//! Original mask control ranges and view-only brush/overlay state.
//! Kept separate from catalog edits, which use the retained engine commands.
use lightcraft_engine::develop::{ControlSpec, LocalAdjustments, MaskShape, Section, Track};
use lightcraft_engine::pipeline::{MaskView, Overlay};

const fn spec(
    id: &'static str,
    label: &'static str,
    min: f64,
    max: f64,
    step: f64,
    decimals: u8,
    track: Track,
) -> ControlSpec {
    ControlSpec {
        id,
        label,
        section: Section::Light,
        min,
        max,
        default: 0.0,
        step,
        decimals,
        track,
    }
}

/// Local adjustment sliders (key = `LocalAdjustments` field name).
pub(super) const LOCAL: &[ControlSpec] = &[
    spec("mask.temp", "Temp", -100.0, 100.0, 1.0, 0, Track::Temp),
    spec("mask.tint", "Tint", -100.0, 100.0, 1.0, 0, Track::Tint),
    spec(
        "mask.exposure",
        "Exposure",
        -4.0,
        4.0,
        0.01,
        2,
        Track::Centered,
    ),
    spec(
        "mask.contrast",
        "Contrast",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.highlights",
        "Highlights",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.shadows",
        "Shadows",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.whites",
        "Whites",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.blacks",
        "Blacks",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.texture",
        "Texture",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.clarity",
        "Clarity",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.dehaze",
        "Dehaze",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec("mask.hue", "Hue", -100.0, 100.0, 1.0, 0, Track::Rainbow),
    spec(
        "mask.saturation",
        "Saturation",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Gradient {
            from: "#7a7a7a",
            to: "#e04a3a",
        },
    ),
    spec(
        "mask.sharpness",
        "Sharpness",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.noise",
        "Noise",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.moire",
        "Moiré",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
    spec(
        "mask.defringe",
        "Defringe",
        -100.0,
        100.0,
        1.0,
        0,
        Track::Centered,
    ),
];

pub(super) fn local_get(a: &LocalAdjustments, key: &str) -> f64 {
    serde_json::to_value(a)
        .ok()
        .and_then(|v| {
            v.get(key.strip_prefix("mask.").unwrap_or(key))
                .and_then(|x| x.as_f64())
        })
        .unwrap_or(0.0)
}

pub(super) struct MaskingState {
    pub component: usize,
    pub pins: bool,
    pub cursor: Option<gpui::Point<gpui::Pixels>>,
    pub drag: Option<super::mask_canvas::MaskDrag>,
    pub brush_alt: bool,
    pub range_drag: Option<bool>,
    pub range_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    pub map_restore: Option<(bool, MaskView)>,
    pub add_sample: bool,
    pub exclude_object: bool,
    pub describe: Option<&'static str>,
    pub adding: Option<&'static str>,
    pub context: Option<u32>,
    pub renaming: Option<(u32, Option<usize>)>,
    pub overlay: bool,
    pub all: bool,
    pub view: MaskView,
    pub color: [u8; 3],
    pub opacity: u8,
    pub brush_size: f64,
    pub brush_feather: f64,
    pub brush_flow: f64,
    pub brush_erase: bool,
    pub auto_mask: bool,
}
impl Default for MaskingState {
    fn default() -> Self {
        Self {
            component: 0,
            pins: true,
            cursor: None,
            drag: None,
            brush_alt: false,
            range_drag: None,
            range_bounds: Default::default(),
            map_restore: None,
            add_sample: false,
            exclude_object: false,
            describe: None,
            adding: None,
            context: None,
            renaming: None,
            overlay: true,
            all: false,
            view: MaskView::Color,
            color: [230, 30, 40],
            opacity: 50,
            brush_size: 0.03,
            brush_feather: 50.,
            brush_flow: 100.,
            brush_erase: false,
            auto_mask: false,
        }
    }
}
impl MaskingState {
    pub(super) fn overlay(&self, active: Option<u32>) -> Overlay {
        if !self.overlay {
            return Overlay::None;
        }
        if self.all {
            return Overlay::AllMasks {
                view: self.view,
                color: self.color,
                opacity: self.opacity,
            };
        }
        active
            .and_then(|id| u16::try_from(id).ok())
            .map_or(Overlay::None, |id| Overlay::Mask {
                id,
                view: self.view,
                color: self.color,
                opacity: self.opacity,
            })
    }
    pub(super) fn brush_params(&self, points: Vec<[f64; 2]>) -> serde_json::Value {
        serde_json::json!({ "points": points, "size": self.brush_size,
            "feather": self.brush_feather, "flow": self.brush_flow,
            "erase": self.brush_erase != self.brush_alt, "autoMask": self.auto_mask })
    }
}
pub(super) fn kind_label(shape: &MaskShape) -> &'static str {
    match shape {
        MaskShape::Brush { .. } => "Brush",
        MaskShape::Linear { .. } => "Linear Gradient",
        MaskShape::Radial { .. } => "Radial Gradient",
        MaskShape::ColorRange { .. } => "Color Range",
        MaskShape::LuminanceRange { .. } => "Luminance Range",
        MaskShape::DepthRange { .. } => "Depth Range",
        MaskShape::Subject => "Subject",
        MaskShape::Sky => "Sky",
        MaskShape::Background => "Background",
        MaskShape::Object { .. } => "Object",
        MaskShape::Prompt { .. } => "Describe",
        MaskShape::People { .. } => "People",
        MaskShape::Landscape { .. } => "Landscape",
    }
}
#[cfg(test)]
mod tests {
    use super::{LOCAL, MaskingState, local_get};
    use lightcraft_engine::develop::LocalAdjustments;
    #[test]
    fn mask_controls_preserve_original_ranges_and_brush_options() {
        assert_eq!(LOCAL.len(), 17);
        let exposure = LOCAL.iter().find(|s| s.id == "mask.exposure").unwrap();
        assert_eq!((exposure.min, exposure.max, exposure.step), (-4., 4., 0.01));
        let mut adjustments = LocalAdjustments::default();
        adjustments.temp = 25.;
        assert_eq!(local_get(&adjustments, "mask.temp"), 25.);
        let mut state = MaskingState {
            brush_erase: true,
            auto_mask: true,
            brush_size: 0.125,
            brush_flow: 30.,
            ..Default::default()
        };
        let params = state.brush_params(vec![[0.2, 0.4]]);
        assert_eq!(params["erase"], true);
        assert_eq!(params["autoMask"], true);
        assert_eq!(params["size"], 0.125);
        assert_eq!(params["flow"], 30.);
        assert_eq!(params["points"][0], serde_json::json!([0.2, 0.4]));
        state.brush_alt = true;
        assert_eq!(state.brush_params(vec![])["erase"], false);
        state.brush_erase = false;
        assert_eq!(state.brush_params(vec![])["erase"], true);
    }
}

pub(super) fn tool(shape: &MaskShape) -> Option<&'static str> {
    match shape {
        MaskShape::Brush { .. } => Some("brush"),
        MaskShape::Linear { .. } => Some("linear"),
        MaskShape::Radial { .. } => Some("radial"),
        MaskShape::ColorRange { .. } => Some("colorRange"),
        MaskShape::Object { .. } => Some("object"),
        _ => None,
    }
}
