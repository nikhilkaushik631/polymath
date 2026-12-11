//! Independent pixel goldens and real PNG publication/reopen checks.
//! The fixture generator is standard-library Python, with full-2D Gaussian
//! convolution rather than this implementation's separable row-ring algorithm.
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
    parameters: BTreeMap<String, u16>,
    tolerance: u8,
    expected: Vec<[u8; 4]>,
}

impl Case {
    fn operation(&self) -> Operation {
        match self.operation.as_str() {
            "blur-image" => Operation::Blur {
                radius: self.parameters["radius"].try_into().unwrap(),
            },
            "edge-detection" => Operation::EdgeDetection,
            "emboss-image" => Operation::Emboss,
            "pixel-art-maker" => Operation::Pixelate {
                block_size: self.parameters["block_size"],
            },
            "sharpen-image" => Operation::Sharpen,
            "grayscale-image" => Operation::Grayscale,
            "invert-image" => Operation::Invert,
            "threshold-image" => Operation::Threshold { cutoff: 128 },
            "posterize-image" => Operation::Posterize { levels: 4 },
            "solarize-image" => Operation::Solarize { cutoff: 128 },
            operation => panic!("Unexpected independent fixture operation: {operation}"),
        }
    }
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!(
        "../../docs/testing/image-spatial-fixtures.json"
    ))
    .unwrap()
}

fn compare(case: &Case, actual: &[[u8; 4]], codec_tolerance: u8) {
    assert_eq!(actual.len(), case.expected.len(), "{} count", case.case);
    for (index, (actual, expected)) in actual.iter().zip(&case.expected).enumerate() {
        // Alpha participates in the oracle, including rounded-zero coverage.
        assert!(
            actual[3].abs_diff(expected[3]) <= case.tolerance,
            "{} pixel {index} alpha: actual {actual:?}, expected {expected:?}",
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
fn spatial_effects_match_52_independent_rgba_vectors() {
    let corpus = corpus();
    assert_eq!(corpus.cases.len(), 52);
    let mut ids = BTreeSet::new();
    let mut operations = BTreeSet::new();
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
        if case.strength == 0 {
            assert_eq!(image.data, source.pixels, "{} exact identity", case.case);
        }
    }
    assert_eq!(operations.len(), 10, "five spatial and five point effects");
}

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "polymath-image-spatial-test-{}-{}",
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
fn spatial_effects_png_exports_reopen_with_goldens_and_preserve_source_files() {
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
        // The oracle uses exact supplied straight-RGBA input. Prove the PNG
        // import has not silently changed it before judging effect pixels.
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
        // One RGB value permits the documented sRGB float codec roundtrip;
        // alpha remains governed by the independent oracle tolerance alone.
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
