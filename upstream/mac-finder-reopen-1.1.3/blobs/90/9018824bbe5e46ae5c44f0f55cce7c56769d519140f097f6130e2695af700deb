//! The dedicated lossless WebP preset through its tool and command entry points.

use pdfcraft_automation::{Automation, Content, ToolError, tools};
use pdfcraft_engine::DocId;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn call(a: &mut Automation, name: &str, args: Value) -> Value {
    match a.call(name, &args).unwrap_or_else(|error| panic!("{name}: {error}")).remove(0) {
        Content::Json(value) => value,
        other => panic!("{name}: expected JSON, got {other:?}"),
    }
}

fn output(result: &Value) -> PathBuf {
    assert_eq!(result["count"], 1);
    let files = result["files"].as_array().unwrap();
    assert_eq!(files.len(), 1);
    PathBuf::from(files[0].as_str().unwrap())
}

fn decoded(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let image = craft_image_codecs::decode(bytes).unwrap();
    let rgba = image.converted(craft_image_codecs::ChannelLayout::Rgba, craft_image_codecs::SampleType::U8);
    (rgba.width(), rgba.height(), rgba.data().to_vec())
}

fn assert_lossless_webp(path: &Path) -> Vec<u8> {
    assert_eq!(path.extension().and_then(|s| s.to_str()), Some("webp"));
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(bytes.get(..4), Some(b"RIFF".as_slice()));
    assert_eq!(bytes.get(8..12), Some(b"WEBP".as_slice()));
    assert!(bytes.windows(4).any(|chunk| chunk == b"VP8L"), "lossless WebP bitstream");
    bytes
}

#[test]
fn webp_preset_and_command_export_current_pixels_without_changing_the_source_or_png_default() {
    let root = tempfile::tempdir().unwrap();
    let mut a = Automation::new().with_root(root.path()).unwrap().with_clock(|| 0);
    let definitions = tools();
    let preset = definitions.iter().find(|tool| tool.name == "doc_export_webp").expect("WebP preset registered");
    assert_eq!(preset.command, Some("export.webp"));
    assert_eq!(definitions.iter().filter(|tool| tool.command == Some("export.webp")).count(), 1);
    let doc = call(&mut a, "doc_create", json!({"from":"blank","pages":2,"width":200,"height":300}))["doc"].as_u64().unwrap();
    call(&mut a, "doc_save", json!({"doc":doc,"path":"source.pdf"}));
    let source = std::fs::read(root.path().join("source.pdf")).unwrap();
    call(&mut a, "page_add_text", json!({"doc":doc,"page":2,"text":"Unsaved WebP content","at":[20,40],"width":170,"size":12}));
    let state = a.session().get(DocId(doc)).unwrap();
    let before = (state.dirty, state.undo_depth(), state.edit_generation());
    assert!(before.0, "exercise an unsaved edit");
    let working = a.session().save_bytes(DocId(doc)).unwrap();

    let all = call(&mut a, "doc_export_webp", json!({"doc":doc,"folder":"all","dpi":72}));
    assert_eq!(all["count"], 2, "omitting pages exports all pages");
    assert_eq!(all["files"].as_array().unwrap().len(), 2);
    for file in all["files"].as_array().unwrap() {
        let path = Path::new(file.as_str().unwrap());
        assert!(path.starts_with(root.path().canonicalize().unwrap()));
        let pixels = decoded(&assert_lossless_webp(path));
        assert_eq!((pixels.0, pixels.1), (200, 300), "72 dpi retains page dimensions");
    }

    let result = call(&mut a, "command_run", json!({"id":"export.webp","params":{"doc":doc,"folder":"selected","dpi":72,"pages":[2]}}));
    let path = output(&result);
    assert!(path.file_name().unwrap().to_string_lossy().ends_with("_page_2.webp"));
    assert_eq!(std::fs::read_dir(root.path().join("selected")).unwrap().count(), 1);
    let webp = decoded(&assert_lossless_webp(&path));
    assert!(webp.2.chunks_exact(4).any(|pixel| pixel[0] < 200 && pixel[3] == 255), "the unsaved text is present, not a blank page");

    let png = output(&call(&mut a, "doc_export_images", json!({"doc":doc,"folder":"png","dpi":72,"pages":[2]})));
    assert_eq!(png.extension().and_then(|s| s.to_str()), Some("png"));
    let png = std::fs::read(png).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "generic export still defaults to PNG");
    assert_eq!(webp, decoded(&png), "lossless preset matches the existing PNG render pixel for pixel");
    let state = a.session().get(DocId(doc)).unwrap();
    assert_eq!((state.dirty, state.undo_depth(), state.edit_generation()), before);
    assert_eq!(a.session().save_bytes(DocId(doc)).unwrap().as_ref(), working.as_ref());
    assert_eq!(std::fs::read(root.path().join("source.pdf")).unwrap(), source);
}

#[test]
fn webp_preset_refuses_paths_outside_the_root_and_inapplicable_options_before_writing() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("root");
    std::fs::create_dir(&root).unwrap();
    let mut a = Automation::new().with_root(&root).unwrap().with_clock(|| 0);
    let doc = call(&mut a, "doc_create", json!({"from":"blank","width":20,"height":30}))["doc"].as_u64().unwrap();
    let outside = parent.path().join("outside");
    for folder in ["../outside".to_owned(), outside.to_string_lossy().into_owned()] {
        let error = a.call("doc_export_webp", &json!({"doc":doc,"folder":folder,"dpi":72})).unwrap_err();
        assert!(error.to_string().contains("outside"), "{error}");
        assert!(!outside.exists(), "a refused path is not created");
    }
    for (index, mut args) in [
        json!({"format":"png"}),
        json!({"format":"webp"}),
        json!({"quality":80}),
        json!({"dpi":17}),
        json!({"dpi":1201}),
        json!({"dpi":"72"}),
        json!({"pages":[]}),
        json!({"pages":[0]}),
        json!({"pages":[2]}),
    ]
    .into_iter()
    .enumerate()
    {
        let folder = format!("invalid-{index}");
        args["doc"] = json!(doc);
        args["folder"] = json!(folder);
        assert!(matches!(a.call("doc_export_webp", &args), Err(ToolError::InvalidArgs(_))), "{args}");
        assert!(!root.join(folder).exists(), "invalid options are refused before creating output");
    }
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    assert_eq!(a.session().get(DocId(doc)).unwrap().undo_depth(), 0);
}

#[test]
fn webp_preset_accepts_the_supported_dpi_endpoints() {
    let root = tempfile::tempdir().unwrap();
    let mut a = Automation::new().with_root(root.path()).unwrap().with_clock(|| 0);
    let doc = call(&mut a, "doc_create", json!({"from":"blank","width":72,"height":72}))["doc"].as_u64().unwrap();
    for dpi in [18, 1200] {
        let result = call(&mut a, "doc_export_webp", json!({"doc":doc,"folder":format!("dpi-{dpi}"),"dpi":dpi}));
        let pixels = decoded(&assert_lossless_webp(&output(&result)));
        assert_eq!((pixels.0, pixels.1), (dpi, dpi));
    }
}
