//! Original synthetic vectors computed independently in standard-library Python.
//! PNG publication/reopen checks exercise the normal image pipeline and protect
//! original source bytes. These are not native UI or reference-parity claims.
use super::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Corpus {
    sources: BTreeMap<String, Source>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Source {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 4]>,
}

impl Source {
    fn raster(&self) -> Rgba8 {
        Rgba8 {
            width: self.width,
            height: self.height,
            data: self.pixels.clone(),
        }
    }
}

#[derive(Deserialize)]
struct Case {
    case: String,
    operation: String,
    source: String,
    strength: u8,
    parameters: serde_json::Value,
    tolerance: u8,
    expected: Vec<[u8; 4]>,
}

impl Case {
    fn unsigned(&self, key: &str) -> u64 {
        self.parameters[key].as_u64().unwrap()
    }

    fn color(&self, key: &str) -> [u8; 3] {
        serde_json::from_value(self.parameters[key].clone()).unwrap()
    }

    fn operation(&self) -> Operation {
        match self.operation.as_str() {
            "sepia-image" => Operation::Sepia,
            "duotone-image" => Operation::Duotone {
                shadows: self.color("shadows"),
                highlights: self.color("highlights"),
            },
            "colorize-image" => Operation::Colorize {
                color: self.color("color"),
            },
            "gamma-correction" => Operation::Gamma {
                hundredths: self.unsigned("hundredths").try_into().unwrap(),
            },
            "hue-shift-image" => Operation::HueShift {
                degrees: self.parameters["degrees"]
                    .as_i64()
                    .unwrap()
                    .try_into()
                    .unwrap(),
            },
            "vignette-image" => Operation::Vignette {
                size: self.unsigned("size").try_into().unwrap(),
            },
            "film-grain-image" => Operation::FilmGrain {
                amount: self.unsigned("amount").try_into().unwrap(),
                seed: self.unsigned("seed").try_into().unwrap(),
            },
            "pencil-sketch-image" => Operation::PencilSketch {
                line_strength: self.unsigned("line_strength").try_into().unwrap(),
            },
            "halftone-image" => Operation::Halftone {
                dot_size: self.unsigned("dot_size").try_into().unwrap(),
            },
            operation => panic!("Unexpected independent tonal operation: {operation}"),
        }
    }
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!("../../docs/testing/image-tonal-fixtures.json")).unwrap()
}

fn compare(case: &Case, actual: &[[u8; 4]], codec_tolerance: u8) {
    assert_eq!(actual.len(), case.expected.len(), "{} count", case.case);
    for (index, (actual, expected)) in actual.iter().zip(&case.expected).enumerate() {
        assert_eq!(
            actual[3], expected[3],
            "{} pixel {index}: alpha must remain exact",
            case.case
        );
        for channel in 0..3 {
            assert!(
                actual[channel].abs_diff(expected[channel]) <= case.tolerance + codec_tolerance,
                "{} pixel {index} channel {channel}: actual {actual:?}, expected {expected:?}",
                case.case
            );
        }
    }
}

#[test]
fn tonal_effects_match_independent_rgba_vectors_and_repeat_seeded_grain() {
    let corpus = corpus();
    assert_eq!(corpus.cases.len(), 54);
    let mut ids = BTreeSet::new();
    let mut operations = BTreeSet::new();
    let mut seeded = BTreeMap::new();
    for case in &corpus.cases {
        assert!(ids.insert(&case.case));
        operations.insert(&case.operation);
        let source = &corpus.sources[&case.source];
        let mut image = source.raster();
        effects::apply_with_strength(
            &mut image,
            &case.operation(),
            case.strength,
            &AtomicBool::new(false),
        )
        .unwrap_or_else(|error| panic!("{}: {error}", case.case));
        assert_eq!((image.width, image.height), (source.width, source.height));
        compare(case, &image.data, 0);
        for (actual, original) in image.data.iter().zip(&source.pixels) {
            assert_eq!(actual[3], original[3], "{} source alpha", case.case);
        }
        if case.strength == 0
            || matches!(
                case.case.as_str(),
                "gamma-boundary-100"
                    | "hue-sector-shift-0"
                    | "vignette-neutral"
                    | "vignette-single-pixel-center"
            )
        {
            assert_eq!(image.data, source.pixels, "{} exact identity", case.case);
        }
        if case.operation == "film-grain-image" {
            let mut repeated = source.raster();
            effects::apply_with_strength(
                &mut repeated,
                &case.operation(),
                case.strength,
                &AtomicBool::new(false),
            )
            .unwrap();
            assert_eq!(repeated.data, image.data, "{} repeat seed", case.case);
            seeded.insert(case.case.as_str(), image.data);
        }
    }
    assert_eq!(operations.len(), 9);
    assert_ne!(
        seeded["grain-maximum-seed"], seeded["grain-other-seed"],
        "A changed grain seed changes these fixed visible pixels"
    );
}

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "polymath-image-tonal-test-{}-{}",
            std::process::id(),
            EXPORT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn tonal_effects_png_exports_reopen_with_goldens_and_preserve_source_files() {
    let corpus = corpus();
    let scratch = Scratch::new();
    let mut total_output = 0;
    for case in &corpus.cases {
        let source = &corpus.sources[&case.source];
        let source_bytes = codecs::encode_png(
            &EncodeImage::rgba8(&source.raster()),
            &EncodeMeta::default(),
        )
        .unwrap();
        let input = scratch.0.join(format!("{}-input.png", case.case));
        let output = scratch.0.join(format!("{}-output.png", case.case));
        fs::write(&input, &source_bytes).unwrap();
        let imported = codecs::decode(&source_bytes, DecodeOptions::default())
            .unwrap()
            .to_srgb8();
        assert_eq!(imported.data, source.pixels, "{} imported PNG", case.case);
        let options = Options {
            operation: case.operation(),
            effect_strength: case.strength,
            format: OutputFormat::Png,
            ..Default::default()
        };
        let result = process_file(&input, &options, &AtomicBool::new(false))
            .unwrap_or_else(|error| panic!("{} export: {error}", case.case));
        let bytes = result.output.expect("effect emits a new image");
        total_output += bytes.len();
        assert!(total_output < 1024 * 1024, "bounded synthetic PNG outputs");
        assert_eq!(codecs::sniff(&bytes), Some(Format::Png));
        publish_new(&input, &output, &bytes, &AtomicBool::new(false)).unwrap();
        let reopened = fs::read(&output).unwrap();
        assert_eq!(reopened, bytes, "{} publication", case.case);
        let actual = codecs::decode(&reopened, DecodeOptions::default())
            .unwrap()
            .to_srgb8();
        assert_eq!((actual.width, actual.height), (source.width, source.height));
        // Alpha stays exact. One extra RGB value permits the sRGB codec
        // roundtrip; only hue has the separately documented oracle tolerance.
        compare(case, &actual.data, 1);
        assert_eq!(
            fs::read(&input).unwrap(),
            source_bytes,
            "{} original file",
            case.case
        );
        assert!(
            result
                .warnings
                .iter()
                .any(|warning| warning.contains("metadata"))
        );
    }
    assert_eq!(
        fs::read_dir(&scratch.0).unwrap().count(),
        corpus.cases.len() * 2
    );
}
