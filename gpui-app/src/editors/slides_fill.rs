//! Fill parameters shared by the original Slides background and shape panes.
//! Ported from Slides ui-egui/fillui.rs and ribbon.rs.
//! Copyright 2026 ArtCraft Team and contributors. MIT OR Apache-2.0.
use deckcraft_engine::model::style::{Gradient, GradientShape, GradientStop};
use deckcraft_engine::model::{ColorRef, ColorTransform};
use serde_json::{Value, json};

/// A ColorRef as a command colour parameter.
pub fn cref_param(c: &deckcraft_engine::model::ColorRef) -> Value {
    match &c.base {
        deckcraft_engine::model::ColorBase::Scheme { slot } => {
            let mut o = serde_json::Map::new();
            o.insert("scheme".into(), json!(slot.xml_name()));
            for m in &c.mods {
                if let Some(v) = m.value() {
                    o.insert(m.xml_name().into(), json!(v));
                }
            }
            Value::Object(o)
        }
        deckcraft_engine::model::ColorBase::Rgb { rgb } if c.mods.is_empty() => {
            json!(format!("#{}", rgb.hex()))
        }
        deckcraft_engine::model::ColorBase::Rgb { rgb } => {
            let mut o = serde_json::Map::new();
            o.insert("rgb".into(), json!(format!("#{}", rgb.hex())));
            for m in &c.mods {
                if let Some(v) = m.value() {
                    o.insert(m.xml_name().into(), json!(v));
                }
            }
            Value::Object(o)
        }
        _ => json!("#000000"),
    }
}

/// A default two-stop gradient on `base`: the colour and a darker shade.
pub fn default_gradient(base: ColorRef, angle: f64) -> Gradient {
    let mut dark = base.clone();
    dark.mods.push(ColorTransform::LumMod(60_000));
    Gradient {
        stops: vec![
            GradientStop {
                pos: 0.0,
                color: base,
            },
            GradientStop {
                pos: 1.0,
                color: dark,
            },
        ],
        shape: GradientShape::Linear {
            angle,
            scaled: false,
        },
        rotate_with_shape: true,
    }
}

/// The command parameter for `g` (`shape.fill {gradient}` / `design.background {gradient}`).
pub fn gradient_json(g: &Gradient) -> Value {
    let stops: Vec<Value> = g
        .stops
        .iter()
        .map(|s| json!([s.pos, cref_param(&s.color)]))
        .collect();
    match &g.shape {
        GradientShape::Linear { angle, .. } => {
            json!({"stops": stops, "kind": "linear", "angle": angle, "rotateWithShape": g.rotate_with_shape})
        }
        GradientShape::Path { path, focus } => {
            let kind = match path.as_str() {
                "rect" => "rectangular",
                "shape" => "path",
                _ => "radial",
            };
            json!({"stops": stops, "kind": kind, "focus": focus, "rotateWithShape": g.rotate_with_shape})
        }
    }
}

pub fn alpha_of(c: &ColorRef) -> f64 {
    c.mods
        .iter()
        .find_map(|m| {
            if let ColorTransform::Alpha(a) = m {
                Some(*a as f64 / 100_000.0)
            } else {
                None
            }
        })
        .unwrap_or(1.0)
}

pub fn with_alpha(mut c: ColorRef, a: f64) -> ColorRef {
    c.mods.retain(|m| !matches!(m, ColorTransform::Alpha(_)));
    if a < 0.999 {
        c.mods.push(ColorTransform::Alpha(
            (a.clamp(0.0, 1.0) * 100_000.0).round() as i32,
        ));
    }
    c
}

pub fn preset_gradients(base: ColorRef) -> Vec<Gradient> {
    let mut light = base.clone();
    light.mods.extend([
        ColorTransform::LumMod(40_000),
        ColorTransform::LumOff(60_000),
    ]);
    let mut dark = base.clone();
    dark.mods.push(ColorTransform::LumMod(50_000));
    vec![
        default_gradient(base.clone(), 90.),
        Gradient {
            stops: vec![
                GradientStop {
                    pos: 0.,
                    color: light.clone(),
                },
                GradientStop {
                    pos: 1.,
                    color: base.clone(),
                },
            ],
            ..default_gradient(base.clone(), 90.)
        },
        Gradient {
            stops: vec![
                GradientStop {
                    pos: 0.,
                    color: base.clone(),
                },
                GradientStop {
                    pos: 1.,
                    color: dark.clone(),
                },
            ],
            ..default_gradient(base.clone(), 0.)
        },
        Gradient {
            stops: vec![
                GradientStop {
                    pos: 0.,
                    color: light.clone(),
                },
                GradientStop {
                    pos: 0.5,
                    color: base.clone(),
                },
                GradientStop {
                    pos: 1.,
                    color: dark.clone(),
                },
            ],
            ..default_gradient(base.clone(), 45.)
        },
        Gradient {
            stops: vec![
                GradientStop {
                    pos: 0.,
                    color: light,
                },
                GradientStop {
                    pos: 1.,
                    color: dark,
                },
            ],
            shape: GradientShape::Path {
                path: "circle".into(),
                focus: [0.5; 4],
            },
            rotate_with_shape: true,
        },
        Gradient {
            stops: vec![
                GradientStop {
                    pos: 0.,
                    color: base.clone(),
                },
                GradientStop {
                    pos: 1.,
                    color: with_alpha(base, 0.),
                },
            ],
            ..default_gradient(
                ColorRef::scheme(deckcraft_engine::model::SchemeSlot::Accent1),
                90.,
            )
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editors::slides::SlidesEditor;
    use deckcraft_engine::model::{Background, Fill, SchemeSlot};
    #[test]
    fn gradient_controls_preserve_theme_alpha_master_target_and_native_roundtrip() {
        let mut editor = SlidesEditor::new_document().unwrap();
        let base = ColorRef::scheme(SchemeSlot::Accent2);
        let mut gradient = default_gradient(base, 45.);
        gradient.stops[0].color = with_alpha(gradient.stops[0].color.clone(), 0.35);
        gradient.stops.push(GradientStop {
            pos: 0.4,
            color: ColorRef::scheme(SchemeSlot::Accent3),
        });
        gradient.stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
        editor
            .command(
                "design.background",
                json!({"gradient":gradient_json(&gradient)}),
            )
            .unwrap();
        let slide = editor.session.doc().unwrap().doc.slides[0]
            .background
            .clone();
        let Some(Background::Fill {
            fill: Fill::Gradient(stored),
        }) = &slide
        else {
            panic!("gradient expected")
        };
        assert_eq!(stored.stops.len(), 3);
        assert_eq!(alpha_of(&stored.stops[0].color), 0.35);
        assert!(!stored.rotate_with_shape);
        editor.command("view.slideMaster", json!({})).unwrap();
        let original = editor.session.doc().unwrap().doc.masters[0]
            .background
            .clone();
        editor
            .command(
                "design.background",
                json!({"color":{"scheme":"accent4","lumMod":50000}}),
            )
            .unwrap();
        assert_eq!(
            editor.session.doc().unwrap().doc.slides[0].background,
            slide
        );
        editor.undo().unwrap();
        assert_eq!(
            editor.session.doc().unwrap().doc.masters[0].background,
            original
        );
        editor.command("view.closeMaster", json!({})).unwrap();
        let doc = editor.session.doc().unwrap().doc.clone();
        let bytes = deckcraft_engine::cmd::file::save_bytes(&doc, "deckcraft").unwrap();
        let reopened =
            deckcraft_engine::cmd::file::open_presentation("gradient.deckcraft", &bytes).unwrap();
        assert_eq!(reopened.slides[0].background, slide);
    }
}
