use super::*;
fn prepared(source: &str, options: serde_json::Value) -> Prepared {
    prepare(
        "svg-tools",
        source,
        &Options::parse(&options).unwrap(),
        &|| false,
    )
    .unwrap()
}
#[test]
fn all_routes_keep_their_complete_options() {
    for route in ROUTES {
        assert!(initial_view(route).is_ok());
        assert!(
            prepare(
                route,
                "<svg width=\"8\" height=\"4\"/>",
                &Options::default(),
                &|| false
            )
            .is_ok()
        );
    }
}
#[test]
fn namespace_roundtrip_and_semantic_text_survive() {
    let p = prepared(
        "<s:svg xmlns:s=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"4\"><s:text xml:space=\"preserve\"> A  B<s:tspan> C </s:tspan> D </s:text></s:svg>",
        serde_json::json!({}),
    );
    assert!(p.optimized_svg.contains("xml:space=\"preserve\""));
    assert!(p.optimized_svg.contains(" A  B"));
    assert!(p.optimized_svg.contains(" C "));
    assert!(p.optimized_svg.contains(" D "));
}
#[test]
fn dimensions_and_transparency_are_not_preview_background() {
    let source = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"4\"><rect width=\"4\" height=\"4\" fill=\"red\"/></svg>";
    let light = prepared(source, serde_json::json!({"previewBackground":"Light"}));
    let dark = prepared(source, serde_json::json!({"previewBackground":"Dark"}));
    let a = light.full_raster(&|| false).unwrap();
    let b = dark.full_raster(&|| false).unwrap();
    assert_eq!((a.width, a.height), (16, 8));
    assert_eq!(a.rgba, b.rgba);
    assert_eq!(&a.rgba[..4], &[255, 0, 0, 255]);
    assert_eq!(&a.rgba[a.rgba.len() - 4..], &[0, 0, 0, 0]);
}
#[test]
fn dtd_depth_and_cycles_reject_before_render() {
    assert_eq!(
        prepare(
            "svg-tools",
            "<!DOCTYPE svg><svg/>",
            &Options::default(),
            &|| false
        )
        .err()
        .unwrap()
        .class,
        "doctype-not-supported"
    );
    let deep = format!(
        "<svg>{}{}{}</svg>",
        "<g>".repeat(128),
        "<rect/>",
        "</g>".repeat(128)
    );
    assert_eq!(
        prepare("svg-tools", &deep, &Options::default(), &|| false)
            .err()
            .unwrap()
            .class,
        "depth-limit"
    );
    let cycle = "<svg xmlns=\"http://www.w3.org/2000/svg\"><defs><g id=\"a\"><use href=\"#a\"/></g></defs><use href=\"#a\"/></svg>";
    assert_eq!(
        prepare("svg-tools", cycle, &Options::default(), &|| false)
            .err()
            .unwrap()
            .class,
        "cyclic-reference"
    );
}
#[test]
fn styles_retain_safe_declarations_but_never_remote_resources() {
    let p = prepared(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><style>@\69mport "https://invalid/x";rect{fill:red;stroke:u\72l(https://invalid/y)}</style><rect width="8" height="4"/></svg>"#,
        serde_json::json!({}),
    );
    assert!(p.optimized_svg.contains("fill:red"));
    assert!(!p.optimized_svg.contains("invalid"));
    assert!(!p.diagnostics.is_empty());
}
#[test]
fn cancellation_and_pixel_limits_are_explicit() {
    assert_eq!(
        prepare("svg-tools", "<svg/>", &Options::default(), &|| true)
            .err()
            .unwrap()
            .class,
        "cancelled"
    );
    assert_eq!(
        prepare(
            "svg-tools",
            "<svg width=\"16384\" height=\"16384\"/>",
            &Options {
                scale: 1,
                ..Options::default()
            },
            &|| false
        )
        .err()
        .unwrap()
        .class,
        "pixel-limit"
    );
}
#[test]
fn all_optimizer_switches_have_independent_effect() {
    let source = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:i="http://www.inkscape.org/namespaces/inkscape" width="8" height="4" viewBox="0 0 8 4"><!--keep--><metadata>m</metadata><title>t</title><desc>d</desc><g/><g id="keep" i:label="Layer"/><text xml:space="preserve">A  B</text></svg>"#;
    let p = prepared(
        source,
        serde_json::json!({"removeComments":false,"removeMetadata":false,"removeTitleDesc":true,"removeEditorData":false,"removeEmptyGroups":true,"removeDimensions":true}),
    );
    assert!(p.optimized_svg.contains("<!--keep-->"));
    assert!(p.optimized_svg.contains("<metadata>m</metadata>"));
    assert!(!p.optimized_svg.contains("<title>"));
    assert!(p.optimized_svg.contains("i:label"));
    let doc = roxmltree::Document::parse(&p.optimized_svg).unwrap();
    assert_eq!(
        doc.descendants()
            .filter(|n| n.has_tag_name((SVG_NS, "g")))
            .count(),
        1
    );
    assert!(doc.root_element().attribute("width").is_none());
}
#[test]
fn unsupported_safe_css_reports_error_instead_of_altered_export() {
    for css in [
        "@media (min-width:1px){rect{fill:red}}",
        "@supports (display:block){rect{fill:red}}",
        "@keyframes fade{to{opacity:0}}",
    ] {
        let source = format!(
            "<svg xmlns=\"{SVG_NS}\" width=\"8\" height=\"4\"><style>{css}</style><rect width=\"8\" height=\"4\"/></svg>"
        );
        assert_eq!(
            prepare("svg-tools", &source, &Options::default(), &|| false)
                .err()
                .unwrap()
                .class,
            "unsupported-css"
        );
    }
}
#[test]
fn huge_filter_parameters_reject_before_renderer_arithmetic() {
    for primitive in [
        "<feConvolveMatrix order=\"4294967295\" kernelMatrix=\"1\"/>",
        "<feTurbulence numOctaves=\"4294967295\"/>",
    ] {
        let source = format!(
            "<svg xmlns=\"{SVG_NS}\" width=\"8\" height=\"4\"><defs><filter id=\"f\">{primitive}</filter></defs><rect width=\"8\" height=\"4\" filter=\"url(#f)\"/></svg>"
        );
        assert_eq!(
            prepare("svg-tools", &source, &Options::default(), &|| false)
                .err()
                .unwrap()
                .class,
            "filter-limit"
        );
    }
}
#[test]
fn cdata_css_rewrite_remains_xml_text_and_safe_css() {
    let source = format!(
        "<svg xmlns=\"{SVG_NS}\" width=\"8\" height=\"4\"><style><![CDATA[rect>g{{fill:red;stroke:url(https://invalid/x)}}]]></style></svg>"
    );
    let p = prepared(&source, serde_json::json!({}));
    let doc = roxmltree::Document::parse(&p.optimized_svg).unwrap();
    let style = doc
        .descendants()
        .find(|n| n.has_tag_name((SVG_NS, "style")))
        .unwrap();
    assert_eq!(style.text(), Some("rect>g{fill:red;}"));
}
#[test]
fn unit_suffixes_and_precision_off_do_not_break_geometry() {
    let mut operations = 0;
    assert_eq!(
        numbers::attribute("x", "1.005em", Some(2), &mut operations)
            .unwrap()
            .unwrap(),
        "1.01em"
    );
    assert_eq!(
        numbers::attribute("x", "1.005ex", Some(2), &mut operations)
            .unwrap()
            .unwrap(),
        "1.01ex"
    );
    assert!(numbers::path("M1e-2147483648 0", None, &mut operations).is_err());
}
#[test]
fn stylesheet_pattern_self_and_mutual_cycles_reject_before_renderer_repairs() {
    let self_cycle = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><style>.tile{fill:url(#p)}</style><defs><pattern id="p" patternUnits="userSpaceOnUse" width="2" height="2"><rect class="tile" width="2" height="2"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##;
    let mutual = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><style>#p .tile{fill:url(#q)}#q .tile{fill:url(#p)}</style><defs><pattern id="p" width="2" height="2" patternUnits="userSpaceOnUse"><rect class="tile" width="2" height="2"/></pattern><pattern id="q" width="2" height="2" patternUnits="userSpaceOnUse"><rect class="tile" width="2" height="2"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##;
    for source in [self_cycle, mutual] {
        assert_eq!(
            prepare("svg-tools", source, &Options::default(), &|| false)
                .err()
                .unwrap()
                .class,
            "cyclic-reference"
        );
    }
}
#[test]
fn winning_styles_preserve_valid_resources_and_do_not_keep_losing_cycle_edges() {
    let cases = [
        (".tile{fill:url(#p)}.tile{fill:red}", ""),
        (".tile{fill:url(#p)}", " style=\"fill:red\""),
        ("#safe{fill:red}.tile{fill:url(#p)}", ""),
        (".tile{fill:red!important}.tile{fill:url(#p)}", ""),
    ];
    for (sheet, inline) in cases {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><style>{sheet}.canvas{{fill:url(#p)}}</style><defs><pattern id="p" patternUnits="userSpaceOnUse" width="2" height="2"><rect id="safe" class="tile" width="2" height="2"{inline}/></pattern></defs><rect class="canvas" width="8" height="8"/></svg>"##
        );
        let p = prepared(&source, serde_json::json!({"scale":1}));
        let image = p.full_raster(&|| false).unwrap();
        assert!(image.rgba.chunks_exact(4).all(|p| p == [255, 0, 0, 255]));
        assert!(p.optimized_svg.contains(".canvas{fill:url(#p)}"));
    }
}
#[test]
fn stylesheet_gradient_is_retained_and_local_reuse_does_not_become_a_cycle() {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><style>.paint{fill:url(#g)}</style><defs><linearGradient id="g"><stop stop-color="red"/><stop offset="1" stop-color="red"/></linearGradient></defs><rect class="paint" width="8" height="4"/></svg>"##;
    let p = prepared(source, serde_json::json!({"scale":1}));
    assert!(
        p.full_raster(&|| false)
            .unwrap()
            .rgba
            .chunks_exact(4)
            .all(|p| p == [255, 0, 0, 255])
    );
}
#[test]
fn stylesheet_important_resource_is_not_overridden_by_normal_inline_value() {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><style>.tile{fill:url(#p)!important}</style><defs><pattern id="p" patternUnits="userSpaceOnUse" width="2" height="2"><rect class="tile" style="fill:red" width="2" height="2"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##;
    assert_eq!(
        prepare("svg-tools", source, &Options::default(), &|| false)
            .err()
            .unwrap()
            .class,
        "cyclic-reference"
    );
}
#[test]
fn inherited_stylesheet_paint_does_not_add_edges_to_unpainted_definitions() {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><style>svg{fill:url(#g)}</style><defs><linearGradient id="g"><stop stop-color="red"/><stop offset="1" stop-color="red"/></linearGradient></defs><g><rect width="8" height="4"/></g></svg>"##;
    let p = prepared(source, serde_json::json!({"scale":1}));
    assert!(
        p.full_raster(&|| false)
            .unwrap()
            .rgba
            .chunks_exact(4)
            .all(|p| p == [255, 0, 0, 255])
    );
}

#[test]
fn use_instance_paint_cycles_include_styles_and_inherited_fill() {
    for (sheet, group, attributes) in [
        ("", "", "fill=\"url(#p)\""),
        (".instance{fill:url(#p)}", "", "class=\"instance\""),
        (".context{fill:url(#p)}", "class=\"context\"", ""),
    ] {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><style>{sheet}</style><defs><rect id="shape" width="2" height="2"/><pattern id="p" patternUnits="userSpaceOnUse" width="2" height="2"><g {group}><use href="#shape" {attributes}/></g></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##
        );
        assert_eq!(
            prepare("svg-tools", &source, &Options::default(), &|| false)
                .err()
                .unwrap()
                .class,
            "cyclic-reference"
        );
    }
}
#[test]
fn explicit_target_paint_overrides_use_inheritance_without_false_cycle() {
    for target in ["fill=\"red\"", "style=\"fill:red\"", "class=\"red\""] {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><style>.instance{{fill:url(#p)}}.red{{fill:red}}</style><defs><rect id="shape" {target} width="2" height="2"/><pattern id="p" patternUnits="userSpaceOnUse" width="2" height="2"><use href="#shape" class="instance"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##
        );
        let p = prepared(&source, serde_json::json!({"scale":1}));
        assert!(
            p.full_raster(&|| false)
                .unwrap()
                .rgba
                .chunks_exact(4)
                .all(|pixel| pixel == [255, 0, 0, 255])
        );
    }
}
#[test]
fn use_context_replaces_original_parent_inherited_paint() {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><defs><g fill="url(#p)"><rect id="shape" width="2" height="2"/></g><pattern id="p" patternUnits="userSpaceOnUse" width="2" height="2"><use href="#shape" fill="red"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##;
    let p = prepared(source, serde_json::json!({"scale":1}));
    assert!(
        p.full_raster(&|| false)
            .unwrap()
            .rgba
            .chunks_exact(4)
            .all(|pixel| pixel == [255, 0, 0, 255])
    );
}
#[test]
fn nested_use_inherits_paint_and_explicit_inner_override_wins() {
    for (paint, rejected) in [("", true), ("fill=\"red\"", false)] {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><defs><rect id="shape" width="2" height="2"/><g id="group"><use href="#shape" {paint}/></g><pattern id="p" patternUnits="userSpaceOnUse" width="2" height="2"><use href="#group" fill="url(#p)"/></pattern></defs><rect width="8" height="8" fill="url(#p)"/></svg>"##
        );
        let result = prepare(
            "svg-tools",
            &source,
            &Options {
                scale: 1,
                ..Options::default()
            },
            &|| false,
        );
        if rejected {
            assert_eq!(result.err().unwrap().class, "cyclic-reference");
        } else {
            assert!(
                result
                    .unwrap()
                    .full_raster(&|| false)
                    .unwrap()
                    .rgba
                    .chunks_exact(4)
                    .all(|pixel| pixel == [255, 0, 0, 255])
            );
        }
    }
}

#[test]
fn xlink_use_precedence_selects_actual_inherited_paint_and_safe_override() {
    for nested in [false, true] {
        for (href, xlink, rejected) in [("safe", "actual", true), ("actual", "safe", false)] {
            let inner = format!(r##"<use href="#{href}" xlink:href="#{xlink}" fill="url(#p)"/>"##);
            let (definitions, instance) = if nested {
                (
                    format!(r##"<g id="nested">{inner}</g>"##),
                    r##"<use href="#nested"/>"##.to_owned(),
                )
            } else {
                (String::new(), inner)
            };
            let source = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="8" height="4"><defs><rect id="safe" width="2" height="2" fill="red"/><rect id="actual" width="2" height="2"/>{definitions}<pattern id="p" width="2" height="2" patternUnits="userSpaceOnUse">{instance}</pattern></defs><rect width="8" height="4" fill="url(#p)"/></svg>"##
            );
            let result = prepare(
                "svg-tools",
                &source,
                &Options {
                    scale: 1,
                    ..Options::default()
                },
                &|| false,
            );
            if rejected {
                assert_eq!(result.err().unwrap().class, "cyclic-reference");
            } else {
                assert!(
                    result
                        .unwrap()
                        .full_raster(&|| false)
                        .unwrap()
                        .rgba
                        .chunks_exact(4)
                        .all(|pixel| pixel == [255, 0, 0, 255])
                );
            }
        }
    }
}

#[test]
fn ignored_use_href_does_not_create_structural_cycle_or_fallback() {
    for target in ["safe", "missing"] {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="8" height="4"><defs><rect id="safe" width="8" height="4" fill="red"/></defs><g id="parent"><use href="#parent" xlink:href="#{target}"/></g></svg>"##
        );
        let p = prepared(&source, serde_json::json!({"scale":1}));
        let expected = if target == "safe" {
            [255, 0, 0, 255]
        } else {
            [0, 0, 0, 0]
        };
        assert!(
            p.full_raster(&|| false)
                .unwrap()
                .rgba
                .chunks_exact(4)
                .all(|pixel| pixel == expected)
        );
    }
}

#[test]
fn clipping_geometry_ignores_paint_resources_in_source_and_use_instances() {
    for use_instance in [false, true] {
        let (definitions, clip) = if use_instance {
            (
                r##"<rect id="shape" width="2" height="2" fill="url(#p)" stroke="url(#p)"/>"##,
                r##"<use href="#shape"/>"##,
            )
        } else {
            (
                "",
                r##"<rect width="2" height="2" fill="url(#p)" stroke="url(#p)"/>"##,
            )
        };
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><defs>{definitions}<clipPath id="c">{clip}</clipPath><pattern id="p" width="2" height="2" patternUnits="userSpaceOnUse"><rect width="2" height="2" fill="red" clip-path="url(#c)"/></pattern></defs><rect width="8" height="4" fill="url(#p)"/></svg>"##
        );
        let p = prepared(&source, serde_json::json!({"scale":1}));
        assert!(
            p.full_raster(&|| false)
                .unwrap()
                .rgba
                .chunks_exact(4)
                .all(|pixel| pixel == [255, 0, 0, 255])
        );
    }
}

#[test]
fn clipping_context_retains_actual_clip_path_dependencies() {
    let source = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4"><defs><clipPath id="c"><rect width="2" height="2" fill="url(#p)" clip-path="url(#c)"/></clipPath><pattern id="p" width="2" height="2" patternUnits="userSpaceOnUse"><rect width="2" height="2" fill="red" clip-path="url(#c)"/></pattern></defs><rect width="8" height="4" fill="url(#p)"/></svg>"##;
    assert_eq!(
        prepare("svg-tools", source, &Options::default(), &|| false)
            .err()
            .unwrap()
            .class,
        "cyclic-reference"
    );
}
