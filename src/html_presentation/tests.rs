use super::*;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let mut bytes = [0_u8; 8];
        getrandom::fill(&mut bytes).unwrap();
        let suffix: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let root = std::env::temp_dir().join(format!("polymath-html-presentation-{suffix}"));
        std::fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }
    fn load(&self, source: &str) -> HtmlPresentation {
        HtmlPresentation::load(&self.write("deck.html", source)).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn html(presentation: &HtmlPresentation) -> String {
    String::from_utf8(presentation.response(&presentation.url(), "GET", None).body).unwrap()
}

#[test]
fn generated_design_snapshot_preserves_css_and_has_no_asset_access() {
    use crate::utilities_design_preview::{Preview, prepare};
    let fixtures: serde_json::Value = serde_json::from_str(include_str!(
        "../../docs/testing/utilities-design-generators.json"
    ))
    .unwrap();
    let mut checked = 0;
    for case in fixtures["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        if id == "palette-generator" {
            continue;
        }
        let input = case["input"].as_str().unwrap();
        let params = serde_json::from_value(case["parameters"].clone()).unwrap();
        let output = polymath_local_tools::run(id, input, &params).unwrap();
        let Preview::Html(preview) = prepare(id, input, &params, &output, 640.0, false).unwrap()
        else {
            panic!("CSS fixture must prepare HTML");
        };
        let document = HtmlPresentation::from_generated(preview).unwrap();
        let shell = html(&document);
        assert!(shell.contains(&output.text), "{id}: exact exported CSS");
        assert_eq!(document.slide_count(), 1);
        assert!(document.assets.is_empty());
        assert!(document.csp.contains("connect-src 'none'"));
        assert!(document.csp.contains("img-src 'none'"));
        assert!(document.csp.contains("script-src 'nonce-"));
        assert_eq!(shell.matches("<script nonce=").count(), 1);
        assert_eq!(
            document
                .response(&format!("{}/etc/passwd", document.origin()), "GET", None)
                .status,
            404
        );
        assert_eq!(
            document.response("file:///etc/passwd", "GET", None).status,
            404
        );
        checked += 1;
    }
    assert_eq!(checked, 21);
}

#[test]
fn folio_templates_preserve_order_static_svg_styles_and_source_bytes() {
    let fixture = Fixture::new();
    let source = r##"<!doctype html><title>Demo &amp; deck</title><style>.slide{background:#abc}</style>
        <svg style="display:none"><defs><symbol id="star"><path d="M0 0L1 1"/></symbol></defs></svg>
        <template id="slide-7" aria-label="First"><section class="slide"><h1>Hello</h1><svg viewBox="0 0 20 20"><use href="#star"/></svg></section></template>
        <template id="slide-2" aria-label="Second"><p>Second page</p></template>
        <script>window.clientSpecific = true</script>"##;
    let path = fixture.write("deck.html", source);
    let p = HtmlPresentation::load(&path).unwrap();
    assert_eq!(p.title(), "Demo & deck");
    assert_eq!(
        p.slides()
            .iter()
            .map(|s| s.title.as_str())
            .collect::<Vec<_>>(),
        ["First", "Second"]
    );
    let rendered = html(&p);
    assert!(rendered.contains("viewBox=\"0 0 20 20\""));
    assert!(rendered.contains("<symbol id=\"star\">"));
    assert!(rendered.contains("background:#abc"));
    assert!(!rendered.contains("clientSpecific"));
    assert_eq!(std::fs::read_to_string(path).unwrap(), source);
}

#[test]
fn reveal_vertical_sections_become_flat_pages_and_plain_html_is_one_page() {
    let fixture = Fixture::new();
    let p = fixture.load(r#"<div class="reveal"><div class="slides"><section><section aria-label="A">a</section><section aria-label="B">b</section></section><section aria-label="C">c</section></div></div>"#);
    assert_eq!(p.slide_count(), 3);
    assert_eq!(p.slides()[2].title, "C");
    assert_eq!(
        fixture
            .load("<html><body><h1>A regular page</h1><section>Content</section></body></html>")
            .slide_count(),
        1
    );
}

#[test]
fn active_markup_is_removed_and_csp_allows_only_our_script_nonce() {
    let fixture = Fixture::new();
    let p = fixture.load(r#"<body onload="evil()"><base href="https://evil.test/"><meta http-equiv="refresh" content="0;url=https://evil.test">
       <script nonce="mine">evil()</script><iframe srcdoc="danger"><p>hidden</p></iframe><form><input type="file"><button formaction="https://evil.test">Send</button></form>
       <a href="jav&#x61;script:evil()" onclick="evil()">Link</a><img src="https://evil.test/pixel" onerror="evil()"><svg><foreignObject><script>evil()</script><p onclick="evil()">safe</p></foreignObject></svg>
       <div id="ipc" data-background-iframe="https://evil.test" nonce="mine">Text</div></body>"#);
    let rendered = html(&p);
    for bad in [
        "evil()",
        "srcdoc",
        "<iframe",
        "<form",
        "<input",
        "onerror",
        "onclick",
        "data-background-iframe",
        "nonce=\"mine\"",
        "id=\"ipc\"",
        "https://evil.test",
    ] {
        assert!(!rendered.contains(bad), "found {bad}");
    }
    let response = p.response(&p.url(), "GET", None);
    let csp = &response
        .headers
        .iter()
        .find(|(name, _)| name == "Content-Security-Policy")
        .unwrap()
        .1;
    assert!(csp.contains("script-src 'nonce-"));
    assert!(csp.contains("connect-src 'none'"));
    assert!(csp.contains("frame-src 'none'"));
    assert!(!csp.contains("script-src 'unsafe-inline'"));
}

#[test]
fn local_assets_css_dependencies_and_media_are_immutable_exact_routes() {
    let fixture = Fixture::new();
    fixture.write(
        "styles/main.css",
        r#"@import "nested.css"; .hero { background-image: url('../images/a%20b.gif'); }"#,
    );
    fixture.write("styles/nested.css", "p{color:red}");
    let image = fixture.write("images/a b.gif", b"GIF89a");
    fixture.write("clip.mp4", b"0123456789");
    let p = fixture.load(r#"<link rel="stylesheet" href="styles/main.css"><template id="slide-1"><img src="images/a%20b.gif"><video src="clip.mp4" autoplay></video></template>"#);
    assert_eq!(p.assets.len(), 4);
    assert!(html(&p).contains(&format!(
        "<link rel=\"stylesheet\" href=\"{}/assets/",
        p.origin()
    )));
    std::fs::write(image, b"changed").unwrap();
    assert!(p.assets.values().any(|a| a.bytes == b"GIF89a"));
    assert!(
        p.assets
            .values()
            .filter(|a| a.mime.starts_with("text/css"))
            .all(|a| !String::from_utf8_lossy(&a.bytes).contains("../images"))
    );
    for route in p.assets.keys() {
        assert_eq!(
            p.response(&format!("{}{route}", p.origin()), "GET", None)
                .status,
            200
        );
    }
    assert_eq!(
        p.response(&format!("{}/images/a%20b.gif", p.origin()), "GET", None)
            .status,
        404
    );
    assert_eq!(
        p.response(&format!("{}@evil/index.html", p.origin()), "GET", None)
            .status,
        404
    );
    assert_eq!(p.response(&p.url(), "POST", None).status, 405);
    assert!(!html(&p).contains(" autoplay="));
}

#[test]
fn parent_paths_symlinks_network_css_and_executable_asset_types_are_not_served() {
    let fixture = Fixture::new();
    let root = fixture.0.join("inside");
    std::fs::create_dir(&root).unwrap();
    fixture.write("outside.png", b"private");
    fixture.write("inside/code.js", b"danger()");
    #[cfg(unix)]
    std::os::unix::fs::symlink(fixture.0.join("outside.png"), root.join("escape.png")).unwrap();
    let source = r#"<style>@import 'https://evil.test/a.css'; p { background:url(../outside.png); mask:url(https://evil.test/a.svg) }</style><img src="../outside.png"><img src="escape.png"><img src="code.js">"#;
    let p = HtmlPresentation::load(&fixture.write("inside/deck.html", source)).unwrap();
    assert!(p.assets.is_empty());
    let rendered = html(&p);
    assert!(!rendered.contains("https://evil.test"));
    assert!(!rendered.contains("../outside.png"));
}

#[test]
fn range_and_head_responses_are_bounded_and_validate_invalid_requests() {
    let fixture = Fixture::new();
    fixture.write("clip.mp4", b"0123456789");
    let p = fixture.load("<video src='clip.mp4'></video>");
    let route = p.assets.keys().next().unwrap();
    let url = format!("{}{route}", p.origin());
    let response = p.response(&url, "GET", Some("bytes=2-5"));
    assert_eq!(response.status, 206);
    assert_eq!(response.body, b"2345");
    assert!(
        response
            .headers
            .contains(&("Content-Range".into(), "bytes 2-5/10".into()))
    );
    assert_eq!(p.response(&url, "GET", Some("bytes=-3")).body, b"789");
    let head = p.response(&url, "HEAD", None);
    assert_eq!(head.status, 200);
    assert!(head.body.is_empty());
    for bad in [
        "bytes=99-",
        "bytes=5-2",
        "bytes=-0",
        "bytes=0-1,4-5",
        "units=0-1",
    ] {
        assert_eq!(p.response(&url, "GET", Some(bad)).status, 416, "{bad}");
    }
    assert_eq!(
        byte_range("bytes=0-", 100_000_000),
        Some((0, MAX_RANGE_BYTES - 1))
    );
}

#[test]
fn input_size_slide_count_and_nesting_limits_fail_without_writes() {
    let fixture = Fixture::new();
    let path = fixture.write("huge.html", b"");
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(MAX_SOURCE_BYTES as u64 + 1)
        .unwrap();
    assert!(
        HtmlPresentation::load(&path)
            .unwrap_err()
            .contains("16 MiB")
    );
    let slides = (0..501)
        .map(|n| format!("<template id='slide-{n}'>x</template>"))
        .collect::<String>();
    assert!(
        HtmlPresentation::load(&fixture.write("slides.html", slides))
            .unwrap_err()
            .contains("500")
    );
    assert!(
        HtmlPresentation::load(&fixture.write("nested.html", "<div>".repeat(129)))
            .unwrap_err()
            .contains("128")
    );
    assert!(
        HtmlPresentation::load(&fixture.write("bad.html", [0xff, 0xfe]))
            .unwrap_err()
            .contains("UTF-8")
    );
}

#[cfg(unix)]
#[test]
fn fifo_sources_are_rejected_without_opening_or_waiting_for_a_writer() {
    let fixture = Fixture::new();
    let path = fixture.0.join("pipe.html");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .unwrap()
            .success()
    );
    assert!(
        HtmlPresentation::load(Path::new(&path))
            .unwrap_err()
            .contains("regular file")
    );
}

fn packed(value: serde_json::Value) -> String {
    format!(
        "<!doctype html><script id='folio-package' type='application/json'>{}</script><script>untrustedExportRuntime()</script>",
        value.to_string().replace('<', "\\u003c")
    )
}

#[test]
fn packed_deck_uses_authoritative_order_and_embedded_assets_without_filesystem_fallback() {
    use base64::Engine;
    let fixture = Fixture::new();
    fixture.write("assets/missing.png", b"must not read");
    let packet = packed(serde_json::json!({"deck":{
        "name":"Packed example", "source":"<head><style>.title{color:blue}</style></head><template id='slide-0'>Stale source slide</template>",
        "slides":[{"id":"b","title":"Second first","html":"<section><img src='assets/picture.gif'><img src='assets/missing.png'>Current B</section>"},{"id":"a","title":"First last","html":"<p>Current A</p>"}]
    },"assets":{"assets/picture.gif":base64::engine::general_purpose::STANDARD.encode(b"GIF89a")}}));
    let path = fixture.write("packed.html", &packet);
    let p = HtmlPresentation::load(&path).unwrap();
    assert_eq!(p.title(), "Packed example");
    assert_eq!(p.slides()[0].title, "Second first");
    assert_eq!(p.assets.len(), 1);
    assert_eq!(p.assets.values().next().unwrap().bytes, b"GIF89a");
    let markup = html(&p);
    assert!(markup.contains("Current B"));
    assert!(!markup.contains("Stale source slide"));
    assert!(!markup.contains("untrustedExportRuntime"));
    assert!(markup.contains("color:blue"));
    assert_eq!(std::fs::read_to_string(path).unwrap(), packet);
}

#[test]
fn packed_assets_reject_traversal_duplicates_bad_base64_and_excessive_slides() {
    let fixture = Fixture::new();
    for name in [
        "../escape.png",
        "assets/../escape.png",
        "assets//a.png",
        "assets/./a.png",
        "assets\\a.png",
    ] {
        let packet = packed(
            serde_json::json!({"deck":{"name":"Bad","slides":[{"id":"a","title":"A","html":"<p>A</p>"}]},"assets":{name:"QQ=="}}),
        );
        assert!(
            HtmlPresentation::load(&fixture.write("bad.html", packet)).is_err(),
            "{name}"
        );
    }
    let duplicate = r#"<script type="application/json" id="folio-package">{"deck":{"name":"X","slides":[{"id":"a","title":"A","html":"A"}]},"assets":{"assets/a.png":"QQ==","assets/a.png":"Qg=="}}</script>"#;
    assert!(HtmlPresentation::load(&fixture.write("duplicate.html", duplicate)).is_err());
    let packet = packed(
        serde_json::json!({"deck":{"name":"Bad","slides":[{"id":"a","title":"A","html":"A"}]},"assets":{"assets/a.png":"not base64!"}}),
    );
    assert!(HtmlPresentation::load(&fixture.write("bad64.html", packet)).is_err());
    let slides: Vec<_> = (0..501)
        .map(|n| serde_json::json!({"id":n.to_string(),"title":"A","html":"A"}))
        .collect();
    let packet =
        packed(serde_json::json!({"deck":{"name":"Too many","slides":slides},"assets":{}}));
    assert!(HtmlPresentation::load(&fixture.write("many.html", packet)).is_err());
}

#[test]
fn packed_text_geometry_and_crop_edits_are_materialized_as_inert_markup() {
    let fixture = Fixture::new();
    let packet = packed(serde_json::json!({"deck":{
        "name":"Edited", "slides":[{"id":"a","title":"A","html":"<svg viewBox='0 0 800 600'><g data-node='label' transform='translate(3,4)'><text>Old label</text></g><rect data-node='shape' width='100' height='80'/></svg>"}],
        "metadata":{"label":{"text":"Old label","size":20,"nativeSvg":{"x":10,"y":30,"unitScale":1,"fontFamily":"Arial"}},"shape":{"baseTransform":"translate(3,4)"}},
        "edits":{"label":{"text":"New <safe> label","size":24,"italic":true,"color":"#123456"},"shape":{"matrix":[1,0,0,1,20,30],"crop":[0.1,0.2,0.1,0.2]}}
    },"assets":{}}));
    let p = fixture.load(&packet);
    let rendered = html(&p);
    assert!(!rendered.contains("Old label"));
    assert!(rendered.contains("New &lt;safe&gt; label"));
    assert!(rendered.contains("font-size=\"24\""));
    assert!(rendered.contains("font-style=\"italic\""));
    assert!(rendered.contains("matrix(1,0,0,1,20,30) translate(3,4)"));
    assert!(rendered.contains("inset(20% 10% 20% 10%)"));
    assert!(rendered.contains("data-width=\"1920\" data-height=\"1440\""));
    assert!(p.warnings().is_empty(), "{:?}", p.warnings());
}

#[test]
fn packed_html_text_edits_and_unknown_properties_are_reported_precisely() {
    let fixture = Fixture::new();
    let packet = packed(serde_json::json!({"deck":{
        "name":"Edited HTML", "slides":[{"id":"a","title":"A","html":"<h1 data-node='title'>Old</h1>"}],
        "metadata":{"title":{"text":"Old","htmlText":true,"size":40}},
        "edits":{"title":{"text":"New","matrix":[1,0,0,1,12,15],"unknownEffect":"ignored"}}
    },"assets":{}}));
    let p = fixture.load(&packet);
    assert!(html(&p).contains(">New</h1>"));
    assert!(html(&p).contains("transform:matrix(1,0,0,1,12,15)"));
    assert!(p.warnings().iter().any(|w| w.contains("unsupported")));
}

#[test]
fn svg_aspect_and_plain_document_mode_are_explicit_and_styles_stay_in_inert_templates() {
    let fixture = Fixture::new();
    let svg = fixture.load("<svg width='960' height='720' viewBox='0 0 960 720'><rect width='960' height='720'/></svg>");
    let rendered = html(&svg);
    assert!(rendered.contains("data-width=\"1920\" data-height=\"1440\" data-document=\"false\""));
    let page = fixture.load("<style>:root{--accent:red}body{max-width:800px;margin:auto}.reveal{display:none}p:before{content:':root'}</style><body><p>Scrollable article</p></body>");
    let rendered = html(&page);
    assert!(rendered.contains("data-document=\"true\""));
    let template = rendered
        .find("<template id=\"polymath-slide-styles\">")
        .unwrap();
    assert!(rendered.find("max-width:800px").unwrap() > template);
    assert!(rendered.contains("<template class=\"polymath-page-content\">"));
    assert!(rendered.contains(":host{--accent:red}"));
    assert!(rendered.contains("content:\":root\""));
}

#[test]
fn saved_edit_expansion_is_bounded_before_repeated_content_is_allocated() {
    let fixture = Fixture::new();
    let source = "<p data-node='same'>Original</p>".repeat(100);
    let packet = packed(serde_json::json!({"deck":{
        "name":"Repeated", "slides":[{"id":"a","title":"A","html":source}],
        "metadata":{"same":{"text":"Original","htmlText":true}},
        "edits":{"same":{"text":"z".repeat(100_000)}}
    },"assets":{}}));
    let p = fixture.load(&packet);
    assert!(html(&p).len() < 200_000);
    assert!(p.warnings().iter().any(|w| w.contains("duplicate")));
    let packet = packed(serde_json::json!({"deck":{
        "name":"Many lines", "slides":[{"id":"a","title":"A","html":"<svg><g data-node='many'><text>Original</text></g></svg>"}],
        "metadata":{"many":{"text":"Original","nativeSvg":{"x":0,"y":20,"unitScale":1}}},
        "edits":{"many":{"text":"\n".repeat(200_000)}}
    },"assets":{}}));
    let p = fixture.load(&packet);
    assert!(html(&p).len() < 20_000);
    assert!(p.warnings().iter().any(|w| w.contains("expansion")));
}

#[test]
fn saved_layer_font_and_transform_strings_have_small_explicit_limits() {
    let fixture = Fixture::new();
    for (key, value) in [
        ("fontFamily", "a".repeat(501)),
        ("baseTransform", "a".repeat(4097)),
        ("color", "a".repeat(257)),
    ] {
        let packet = packed(serde_json::json!({"deck":{
            "name":"Oversized", "slides":[{"id":"a","title":"A","html":"<p>A</p>"}],
            "metadata":{"n":{key:value}}
        },"assets":{}}));
        assert!(
            HtmlPresentation::load(&fixture.write("layer.html", packet)).is_err(),
            "{key}"
        );
    }
}
